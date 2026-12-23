//! Appointment series — recurring appointments (v0.9).
//!
//! An [`AppointmentSeries`] is a *plan* that expands into concrete
//! [`crate::models::appointment::Appointment`] rows at create time. The
//! recurrence rule is a deliberately narrow subset of RFC 5545: `FREQ` of
//! `Daily` / `Weekly` / `Monthly`, an `INTERVAL` of 1+, an optional
//! weekly `BYDAY` set, and exactly one of `COUNT` or `UNTIL` for
//! termination. Yearly, sub-daily, `BYMONTHDAY`, etc. are explicitly
//! out of v0.9 scope.
//!
//! Each generated occurrence is a normal `Appointment` row with
//! `series_id = Some(<series.id>)`, `slot_id = None`, and status
//! `Booked`. Per-patient overlap checking still applies — series
//! creation is **atomic**: a single occurrence that conflicts rolls
//! back the whole transaction. Pair with `POST /api/appointment-
//! series/preview` to dry-run the datetimes before commit.

use jiff::civil::{Date, DateTime, Weekday};
use jiff::tz::TimeZone;
use jiff::{Span, Timestamp};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{Error, Result};

/// Hard cap on the number of occurrences any one series may carry. Set
/// to 200 because (a) a daily appointment for two years already hits
/// 730, which is far beyond clinically sensible; (b) the create path
/// runs N per-patient overlap queries and N insert statements in one
/// transaction — bounding N bounds blast radius.
pub const MAX_OCCURRENCES: u32 = 200;

/// Recurrence frequency. RFC 5545's `FREQ`, minus the variants v0.9
/// does not implement (yearly, hourly, minutely, secondly).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Frequency {
    Daily,
    Weekly,
    Monthly,
}

/// Termination condition for a recurrence rule. Exactly one of `Count`
/// or `Until` is present; never both, never neither.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RecurrenceEnd {
    /// Exactly N occurrences (including the first one at
    /// `series.start_datetime`). Must be `>= 1`.
    Count { count: u32 },
    /// Stop after this datetime (inclusive — occurrences whose start
    /// is `<= until` are kept). Must be `>= series.start_datetime`.
    Until {
        #[serde(deserialize_with = "crate::entry_time::required")]
        until: Timestamp,
    },
}

/// One recurrence rule. Mirrors RFC 5545 fields but in struct form
/// rather than the iCal string syntax — we never round-trip to the
/// wire format.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct RecurrenceRule {
    pub frequency: Frequency,
    /// Every N units of `frequency`. `1` = every day/week/month.
    /// Must be `>= 1`.
    pub interval: u32,
    /// For `Frequency::Weekly` only: restrict to these weekdays. When
    /// empty / `None`, the series fires on the same weekday as
    /// `start_datetime`. Ignored for Daily / Monthly.
    #[serde(default, with = "crate::time::weekdays_opt_serde")]
    #[schema(value_type = Option<Vec<String>>, example = json!(["Mon", "Wed"]))]
    pub by_weekday: Option<Vec<Weekday>>,
    pub end: RecurrenceEnd,
}

impl RecurrenceRule {
    /// Lightweight validation. `compute_occurrences` re-validates and
    /// also enforces [`MAX_OCCURRENCES`].
    pub fn validate(&self) -> Result<()> {
        if self.interval == 0 {
            return Err(Error::validation("recurrence interval must be >= 1"));
        }
        match &self.end {
            RecurrenceEnd::Count { count } if *count == 0 => {
                Err(Error::validation("recurrence count must be >= 1"))
            }
            _ => Ok(()),
        }?;
        if let Some(days) = &self.by_weekday
            && self.frequency != Frequency::Weekly
            && !days.is_empty()
        {
            return Err(Error::validation(
                "by_weekday is only meaningful for Frequency::Weekly",
            ));
        }
        Ok(())
    }
}

/// Status of an appointment series. Individual occurrence statuses live
/// on the [`Appointment`](crate::models::appointment::Appointment) rows themselves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum SeriesStatus {
    Active,
    Cancelled,
}

/// The series record. A series row plus N appointment rows are written
/// in one DB transaction at create time.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct AppointmentSeries {
    pub id: Uuid,
    pub person_id: Uuid,
    #[schema(required = true)]
    pub worker_id: Option<Uuid>,
    pub service_type: String,
    /// First occurrence's start time. Subsequent occurrences are
    /// computed as offsets from this.
    pub start_datetime: Timestamp,
    /// Per-occurrence duration. Each generated appointment ends at
    /// `start + duration_minutes`.
    pub duration_minutes: u32,
    pub rule: RecurrenceRule,
    pub status: SeriesStatus,
    #[schema(required = true)]
    pub reason: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl AppointmentSeries {
    pub fn new(
        person_id: Uuid,
        service_type: impl Into<String>,
        start_datetime: Timestamp,
        duration_minutes: u32,
        rule: RecurrenceRule,
    ) -> Self {
        let now = Timestamp::now();
        Self {
            id: Uuid::new_v4(),
            person_id,
            worker_id: None,
            service_type: service_type.into(),
            start_datetime,
            duration_minutes,
            rule,
            status: SeriesStatus::Active,
            reason: None,
            created_at: now,
            updated_at: now,
        }
    }
}

/// Generate the concrete occurrence datetimes for a recurrence rule, in the time zone the clinic keeps.
///
/// `start` is the first occurrence. The others step along the calendar of `tz`, per `rule.frequency` ×
/// `rule.interval`, and keep the local time of day: a 09:00 appointment stays at 09:00 when the clocks
/// change (FR-263). A local time the clocks skip that day is taken an hour later, so the appointment is
/// not lost, and one they repeat is the earlier of the two. `Weekly` counts weeks from the Monday of the
/// first one and fires on each of `by_weekday` in them. For `Monthly`, a day the month does not have is
/// its last day (Jan 31 → Feb 28), and that day is kept from then on (→ Mar 28).
///
/// Returns `Error::Validation` if the rule itself is malformed or if
/// the expanded series would exceed [`MAX_OCCURRENCES`]. The `Until`
/// variant terminates early once the next candidate would exceed
/// `until`. The end of the calendar ends the series.
pub fn compute_occurrences(
    rule: &RecurrenceRule,
    start: Timestamp,
    tz: &TimeZone,
) -> Result<Vec<Timestamp>> {
    rule.validate()?;

    // Cap-check `Count` up front so a 5000-count rule doesn't burn 5000
    // loop iterations before failing.
    if let RecurrenceEnd::Count { count } = &rule.end
        && *count > MAX_OCCURRENCES
    {
        return Err(Error::validation(format!(
            "recurrence count {count} exceeds MAX_OCCURRENCES ({MAX_OCCURRENCES})"
        )));
    }
    if let RecurrenceEnd::Until { until } = &rule.end
        && *until < start
    {
        return Err(Error::validation(
            "recurrence `until` must be >= series start_datetime",
        ));
    }

    let local = start.to_zoned_datetime(tz.clone());
    let (first, time) = (local.date(), local.time());
    let interval = i64::from(rule.interval);
    // A step longer than a span can hold is past the end of the calendar: there is no next date.
    let step = match rule.frequency {
        Frequency::Daily => Span::new().try_days(interval),
        Frequency::Weekly => Span::new().try_weeks(interval),
        Frequency::Monthly => Span::new().try_months(interval),
    }
    .ok();
    let every = |from: Date| {
        std::iter::successors(Some(from), move |d| {
            step.and_then(|by| d.checked_add(by).ok())
        })
    };
    let dates: Box<dyn Iterator<Item = Date>> = match rule.frequency {
        Frequency::Daily | Frequency::Monthly => Box::new(every(first)),
        Frequency::Weekly => {
            let weekdays = match &rule.by_weekday {
                Some(days) if !days.is_empty() => days.clone(),
                _ => vec![first.weekday()],
            };
            let monday = first
                .checked_sub(Span::new().days(first.weekday().to_monday_zero_offset()))
                .map_err(|_| Error::validation("the date is out of range"))?;
            Box::new(
                every(monday)
                    .flat_map(|monday| {
                        (0..7).filter_map(move |n| monday.checked_add(Span::new().days(n)).ok())
                    })
                    .filter(move |d| *d >= first && weekdays.contains(&d.weekday())),
            )
        }
    };

    let mut out: Vec<Timestamp> = Vec::new();
    for date in dates {
        if let RecurrenceEnd::Count { count } = &rule.end
            && !usize::try_from(*count).is_ok_and(|count| out.len() < count)
        {
            break;
        }
        let at = if date == first {
            // As given: it may be the later of two equal local times.
            start
        } else {
            let local = tz.to_ambiguous_timestamp(DateTime::from_parts(date, time));
            match local.compatible() {
                Ok(at) => at,
                Err(_) => break,
            }
        };
        if let RecurrenceEnd::Until { until } = &rule.end
            && at > *until
        {
            break;
        }
        out.push(at);
        // More occurrences than MAX_OCCURRENCES is an error, however the count is held.
        if !u32::try_from(out.len()).is_ok_and(|n| n <= MAX_OCCURRENCES) {
            return Err(Error::validation(format!(
                "expanded recurrence exceeds MAX_OCCURRENCES ({MAX_OCCURRENCES})"
            )));
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dt(y: i16, m: i8, d: i8, h: i8) -> Timestamp {
        crate::time::utc(y, m, d, h, 0, 0)
    }

    fn london() -> TimeZone {
        crate::time::zone(crate::config::env::EXAMPLE_TIME_ZONE).unwrap()
    }

    fn expand(rule: &RecurrenceRule, start: Timestamp) -> Result<Vec<Timestamp>> {
        compute_occurrences(rule, start, &london())
    }

    fn rule(frequency: Frequency, interval: u32, count: u32) -> RecurrenceRule {
        RecurrenceRule {
            frequency,
            interval,
            by_weekday: None,
            end: RecurrenceEnd::Count { count },
        }
    }

    /// The London dates and times of a series, as `2026-10-26 09:00`.
    fn local(out: &[Timestamp]) -> Vec<String> {
        out.iter()
            .map(|t| {
                let z = t.to_zoned_datetime(london());
                let (d, t) = (z.date(), z.time());
                format!("{d} {:02}:{:02}", t.hour(), t.minute())
            })
            .collect()
    }

    /// AD-10: the clocks go back on 25 October 2026 and forward on 28 March 2027.
    #[test]
    fn an_appointment_keeps_its_local_time_when_the_clocks_change() {
        // 09:00 in London in summer is 08:00 UTC.
        let weekly = expand(&rule(Frequency::Weekly, 1, 3), dt(2026, 10, 12, 8)).unwrap();
        assert_eq!(
            weekly,
            [
                dt(2026, 10, 12, 8),
                dt(2026, 10, 19, 8),
                dt(2026, 10, 26, 9)
            ]
        );
        let daily = expand(&rule(Frequency::Daily, 1, 3), dt(2026, 10, 24, 8)).unwrap();
        assert_eq!(
            local(&daily),
            ["2026-10-24 09:00", "2026-10-25 09:00", "2026-10-26 09:00"]
        );
        let monthly = expand(&rule(Frequency::Monthly, 1, 8), dt(2026, 9, 1, 8)).unwrap();
        assert!(
            local(&monthly).iter().all(|t| t.ends_with(" 09:00")),
            "{monthly:?}"
        );
        assert_eq!(monthly.last(), Some(&dt(2027, 4, 1, 8)));
    }

    /// AD-10: a week was numbered 53 times the year plus its ISO number, which jumps at new year.
    #[test]
    fn no_week_is_skipped_at_new_year() {
        let weekly = expand(&rule(Frequency::Weekly, 1, 5), dt(2025, 12, 10, 9)).unwrap();
        assert_eq!(
            weekly,
            [
                dt(2025, 12, 10, 9),
                dt(2025, 12, 17, 9),
                dt(2025, 12, 24, 9),
                dt(2025, 12, 31, 9),
                dt(2026, 1, 7, 9)
            ]
        );
        let fortnightly = expand(&rule(Frequency::Weekly, 2, 3), dt(2026, 12, 18, 9)).unwrap();
        assert_eq!(
            fortnightly,
            [dt(2026, 12, 18, 9), dt(2027, 1, 1, 9), dt(2027, 1, 15, 9)]
        );
        // Whatever the year and the interval, two occurrences are always the same number of days apart.
        for year in 2024..2036 {
            for interval in 1..=6_u32 {
                let out =
                    expand(&rule(Frequency::Weekly, interval, 6), dt(year, 11, 27, 9)).unwrap();
                assert_eq!(out.len(), 6);
                for pair in out.windows(2) {
                    let day = |t| crate::time::date_in(t, &london());
                    assert_eq!(
                        crate::time::day_count(day(pair[0]), day(pair[1])),
                        i64::from(interval) * 7,
                        "{year}, every {interval} weeks"
                    );
                }
            }
        }
    }

    #[test]
    fn a_week_starts_on_monday_and_a_day_at_midnight_where_the_clinic_is() {
        // 00:30 on Monday 1 June in London is still Sunday in UTC.
        let sunday_night = crate::time::utc(2026, 5, 31, 23, 30, 0);
        let out = expand(&rule(Frequency::Weekly, 1, 2), sunday_night).unwrap();
        assert_eq!(local(&out), ["2026-06-01 00:30", "2026-06-08 00:30"]);
        // Every second week from a Wednesday, on Mondays and Wednesdays: the Monday before is not in it.
        let mut every_second = rule(Frequency::Weekly, 2, 4);
        every_second.by_weekday = Some(vec![Weekday::Wednesday, Weekday::Monday]);
        let out = expand(&every_second, dt(2026, 12, 16, 9)).unwrap();
        assert_eq!(
            out,
            [
                dt(2026, 12, 16, 9),
                dt(2026, 12, 28, 9),
                dt(2026, 12, 30, 9),
                dt(2027, 1, 11, 9)
            ]
        );
    }

    #[test]
    fn a_time_the_clocks_skip_moves_an_hour_and_a_repeated_one_is_the_earlier() {
        let night = |d, h| crate::time::utc(2027, 3, d, h, 30, 0);
        // 01:30 does not exist on 28 March 2027.
        let out = expand(&rule(Frequency::Daily, 1, 3), night(27, 1)).unwrap();
        assert_eq!(
            local(&out),
            ["2027-03-27 01:30", "2027-03-28 02:30", "2027-03-29 01:30"]
        );
        // 01:30 happens twice on 25 October 2026, first at 00:30 UTC.
        let utc = |d, h| crate::time::utc(2026, 10, d, h, 30, 0);
        let out = expand(&rule(Frequency::Daily, 1, 2), utc(24, 0)).unwrap();
        assert_eq!(out, [utc(24, 0), utc(25, 0)]);
        // The first occurrence is the instant that was asked for, though it is the later of the two.
        let out = expand(&rule(Frequency::Daily, 1, 2), utc(25, 1)).unwrap();
        assert_eq!(out, [utc(25, 1), utc(26, 1)]);
    }

    #[test]
    fn test_compute_occurrences_daily_count_5() {
        let rule = RecurrenceRule {
            frequency: Frequency::Daily,
            interval: 1,
            by_weekday: None,
            end: RecurrenceEnd::Count { count: 5 },
        };
        let out = expand(&rule, dt(2026, 6, 1, 9)).unwrap();
        assert_eq!(out.len(), 5);
        assert_eq!(out[0], dt(2026, 6, 1, 9));
        assert_eq!(out[4], dt(2026, 6, 5, 9));
    }

    #[test]
    fn test_compute_occurrences_daily_interval_3() {
        let rule = RecurrenceRule {
            frequency: Frequency::Daily,
            interval: 3,
            by_weekday: None,
            end: RecurrenceEnd::Count { count: 3 },
        };
        let out = expand(&rule, dt(2026, 6, 1, 9)).unwrap();
        assert_eq!(
            out,
            vec![dt(2026, 6, 1, 9), dt(2026, 6, 4, 9), dt(2026, 6, 7, 9)]
        );
    }

    #[test]
    fn test_compute_occurrences_weekly_default_same_weekday() {
        // 2026-06-01 is a Monday. Weekly with no by_weekday should fire
        // every Monday.
        let rule = RecurrenceRule {
            frequency: Frequency::Weekly,
            interval: 1,
            by_weekday: None,
            end: RecurrenceEnd::Count { count: 4 },
        };
        let out = expand(&rule, dt(2026, 6, 1, 9)).unwrap();
        assert_eq!(out.len(), 4);
        for d in &out {
            assert_eq!(crate::time::utc_date(*d).weekday(), Weekday::Monday);
        }
        assert_eq!(out[3], dt(2026, 6, 22, 9));
    }

    #[test]
    fn test_compute_occurrences_weekly_by_weekday_mwf() {
        // 2026-06-01 is a Monday. Weekly Mon/Wed/Fri, count=6 → two weeks
        // of MWF appointments.
        let rule = RecurrenceRule {
            frequency: Frequency::Weekly,
            interval: 1,
            by_weekday: Some(vec![Weekday::Monday, Weekday::Wednesday, Weekday::Friday]),
            end: RecurrenceEnd::Count { count: 6 },
        };
        let out = expand(&rule, dt(2026, 6, 1, 9)).unwrap();
        assert_eq!(out.len(), 6);
        assert_eq!(
            out,
            vec![
                dt(2026, 6, 1, 9),  // Mon
                dt(2026, 6, 3, 9),  // Wed
                dt(2026, 6, 5, 9),  // Fri
                dt(2026, 6, 8, 9),  // Mon
                dt(2026, 6, 10, 9), // Wed
                dt(2026, 6, 12, 9), // Fri
            ]
        );
    }

    #[test]
    fn test_compute_occurrences_weekly_until_terminates() {
        let rule = RecurrenceRule {
            frequency: Frequency::Weekly,
            interval: 1,
            by_weekday: None,
            end: RecurrenceEnd::Until {
                until: dt(2026, 6, 14, 9),
            },
        };
        let out = expand(&rule, dt(2026, 6, 1, 9)).unwrap();
        // Mondays 6/1, 6/8 (6/15 is past until).
        assert_eq!(out, vec![dt(2026, 6, 1, 9), dt(2026, 6, 8, 9)]);
    }

    #[test]
    fn test_compute_occurrences_monthly_clamps_to_short_month() {
        // Jan 31, +1 month → Feb 28 (2026 is not a leap year),
        // +1 month → Mar 28 (the clamped day is kept).
        let rule = RecurrenceRule {
            frequency: Frequency::Monthly,
            interval: 1,
            by_weekday: None,
            end: RecurrenceEnd::Count { count: 3 },
        };
        let out = expand(&rule, dt(2026, 1, 31, 9)).unwrap();
        assert_eq!(out[0], dt(2026, 1, 31, 9));
        assert_eq!(out[1], dt(2026, 2, 28, 9));
        // month arithmetic preserves the *clamped* day,
        // not the original 31 — Feb 28 + 1 month = Mar 28.
        assert_eq!(out[2], dt(2026, 3, 28, 9));
    }

    #[test]
    fn test_compute_occurrences_rejects_zero_interval() {
        let rule = RecurrenceRule {
            frequency: Frequency::Daily,
            interval: 0,
            by_weekday: None,
            end: RecurrenceEnd::Count { count: 5 },
        };
        assert!(matches!(
            expand(&rule, dt(2026, 6, 1, 9)),
            Err(Error::Validation(_))
        ));
    }

    #[test]
    fn test_compute_occurrences_rejects_zero_count() {
        let rule = RecurrenceRule {
            frequency: Frequency::Daily,
            interval: 1,
            by_weekday: None,
            end: RecurrenceEnd::Count { count: 0 },
        };
        assert!(matches!(
            expand(&rule, dt(2026, 6, 1, 9)),
            Err(Error::Validation(_))
        ));
    }

    #[test]
    fn test_compute_occurrences_rejects_oversize_count() {
        let rule = RecurrenceRule {
            frequency: Frequency::Daily,
            interval: 1,
            by_weekday: None,
            end: RecurrenceEnd::Count {
                count: MAX_OCCURRENCES + 1,
            },
        };
        assert!(matches!(
            expand(&rule, dt(2026, 6, 1, 9)),
            Err(Error::Validation(_))
        ));
    }

    #[test]
    fn test_compute_occurrences_rejects_until_before_start() {
        let rule = RecurrenceRule {
            frequency: Frequency::Daily,
            interval: 1,
            by_weekday: None,
            end: RecurrenceEnd::Until {
                until: dt(2026, 5, 30, 9),
            },
        };
        assert!(matches!(
            expand(&rule, dt(2026, 6, 1, 9)),
            Err(Error::Validation(_))
        ));
    }

    #[test]
    fn test_compute_occurrences_rejects_by_weekday_on_daily() {
        let rule = RecurrenceRule {
            frequency: Frequency::Daily,
            interval: 1,
            by_weekday: Some(vec![Weekday::Monday]),
            end: RecurrenceEnd::Count { count: 3 },
        };
        assert!(matches!(
            expand(&rule, dt(2026, 6, 1, 9)),
            Err(Error::Validation(_))
        ));
    }

    #[test]
    fn test_appointment_series_new_defaults_active() {
        let s = AppointmentSeries::new(
            Uuid::new_v4(),
            "cardiology",
            dt(2026, 6, 1, 9),
            30,
            RecurrenceRule {
                frequency: Frequency::Weekly,
                interval: 1,
                by_weekday: None,
                end: RecurrenceEnd::Count { count: 4 },
            },
        );
        assert_eq!(s.status, SeriesStatus::Active);
        assert_eq!(s.duration_minutes, 30);
        assert!(s.worker_id.is_none());
    }

    #[test]
    fn a_step_past_the_end_of_the_calendar_ends_the_series_instead_of_panicking() {
        let last = Timestamp::MAX - crate::time::days(1);
        for frequency in [Frequency::Daily, Frequency::Weekly, Frequency::Monthly] {
            let rule = RecurrenceRule {
                frequency,
                interval: u32::MAX,
                by_weekday: None,
                end: RecurrenceEnd::Count { count: 5 },
            };
            let out = expand(&rule, last).expect("expands");
            assert_eq!(out.first().copied(), Some(last));
            assert!(
                out.len() < 5,
                "{frequency:?}: the series stops at the end of the calendar"
            );
        }
    }

    #[test]
    fn until_ranges_exceeding_max_occurrences_are_rejected_for_every_frequency() {
        for (frequency, until) in [
            (Frequency::Daily, dt(2028, 1, 1, 9)),
            (Frequency::Weekly, dt(2035, 1, 1, 9)),
            (Frequency::Monthly, dt(2060, 1, 1, 9)),
        ] {
            let rule = RecurrenceRule {
                frequency,
                interval: 1,
                by_weekday: None,
                end: RecurrenceEnd::Until { until },
            };
            assert!(
                matches!(expand(&rule, dt(2026, 6, 1, 9)), Err(Error::Validation(_))),
                "{frequency:?}"
            );
        }
    }
}
