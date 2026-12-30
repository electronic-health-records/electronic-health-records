//! Fluid balance (EM-4, NF-6): what went in and what came out, and what the entries of a period amount to. Pure: no clock, no
//! database.
//!
//! **A gap is never zero.** An amount that nobody measured says why, a side of the chart with no amount has no total, and
//! there is no balance unless both sides have one. A measured zero is a measured zero. A total over a gap is `partial`, and
//! the best that a period can be is `as-recorded`: nothing here can tell that everybody wrote everything down, so no period
//! is called complete.
//!
//! It holds no clinical figure: no target, no threshold and no opinion on a balance. The two limits below catch mistyping
//! and are ours, from no document.

use crate::clock::parse_rfc3339;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};

/// The most that one entry may say, in millilitres. It is there to catch a slipped digit, and is ours.
pub const LARGEST_ML: f64 = 20_000.0;
/// The longest time that one entry may cover, in hours, so that an amount can be placed on a chart. It is ours.
pub const LONGEST_HOURS: i64 = 24;
/// The longest reason or note, in characters.
pub const TEXT_LIMIT: usize = 500;

/// In or out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Direction {
    /// Into the person.
    In,
    /// Out of the person.
    Out,
}

/// The way in or out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Route {
    /// By mouth.
    Mouth,
    /// Through a feeding tube.
    FeedingTube,
    /// Into a vein.
    Vein,
    /// Another way in, which the note names.
    OtherIn,
    /// Urine.
    Urine,
    /// Stool.
    Stool,
    /// Vomit.
    Vomit,
    /// A drain.
    Drain,
    /// Drawn back or drained from the stomach.
    Stomach,
    /// Another way out, which the note names.
    OtherOut,
}

impl Route {
    /// Every word.
    pub const ALL: [Route; 10] = [
        Route::Mouth,
        Route::FeedingTube,
        Route::Vein,
        Route::OtherIn,
        Route::Urine,
        Route::Stool,
        Route::Vomit,
        Route::Drain,
        Route::Stomach,
        Route::OtherOut,
    ];

    /// Which side of the chart it is on. The entry does not say it a second time, so the two cannot disagree.
    #[must_use]
    pub fn direction(self) -> Direction {
        match self {
            Route::Mouth | Route::FeedingTube | Route::Vein | Route::OtherIn => Direction::In,
            Route::Urine
            | Route::Stool
            | Route::Vomit
            | Route::Drain
            | Route::Stomach
            | Route::OtherOut => Direction::Out,
        }
    }
}

/// How the amount was got.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum How {
    /// Measured.
    Measured,
    /// Judged by eye, or worked out from something else.
    Estimated,
}

impl How {
    /// Every word.
    pub const ALL: [How; 2] = [How::Measured, How::Estimated];
}

/// Whether the entry stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Status {
    /// It stands.
    Recorded,
    /// It was a mistake. It stays, and counts for nothing.
    EnteredInError,
}

impl Status {
    /// Every status.
    pub const ALL: [Status; 2] = [Status::Recorded, Status::EnteredInError];

    /// The word, as stored.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Recorded => "recorded",
            Status::EnteredInError => "entered-in-error",
        }
    }

    /// The status with this word.
    #[must_use]
    pub fn parse(word: &str) -> Option<Status> {
        Status::ALL.into_iter().find(|s| s.as_str() == word)
    }
}

/// One amount, in or out.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FluidRecord {
    /// When it went in or came out, or when the time that it covers ended (RFC 3339).
    pub at: String,
    /// When the time that it covers began, for an amount gathered over time: a bag of urine, an infusion.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    /// The way in or out.
    pub route: Route,
    /// Millilitres, to one decimal. Zero is a finding: none came. It is not for an amount that nobody knows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volume_ml: Option<f64>,
    /// How the amount was got. Required with an amount.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub how: Option<How>,
    /// Why there is no amount.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub not_measured_because: Option<String>,
    /// Anything else. Required for a route that has no word of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Whether it stands.
    pub status: Status,
}

/// Millilitres as whole tenths, so that adding them up is exact. `None` when it is not an amount to one decimal in range.
fn tenths(ml: f64) -> Option<i32> {
    if !(0.0_f64..=LARGEST_ML).contains(&ml) {
        return None;
    }
    let whole = (ml * 10.0).round();
    if (ml * 10.0 - whole).abs() >= 1e-6_f64 {
        return None;
    }
    // Through text, because there is no conversion from a float that can say no.
    format!("{whole:.0}").parse().ok()
}

/// Whole tenths as millilitres.
fn millilitres(tenths: i32) -> f64 {
    f64::from(tenths) / 10.0
}

fn words(out: &mut Vec<String>, what: &str, value: Option<&String>) {
    let Some(value) = value else { return };
    if value.trim().is_empty() {
        out.push(format!("{what} must not be blank"));
    } else if value.chars().count() > TEXT_LIMIT {
        out.push(format!("{what} must be up to {TEXT_LIMIT} characters"));
    }
}

/// What is wrong with an entry, as sentences that name a field and never quote it. `latest` is the last moment that is not
/// in the future; the caller allows for clocks that differ.
#[must_use]
pub fn validate(r: &FluidRecord, latest: Timestamp) -> Vec<String> {
    let mut out = Vec::new();
    words(
        &mut out,
        "not_measured_because",
        r.not_measured_because.as_ref(),
    );
    words(&mut out, "note", r.note.as_ref());
    let at = parse_rfc3339(&r.at);
    match at {
        None => out.push("at must be an RFC 3339 time".into()),
        Some(at) if at > latest => out.push("at must not be in the future".into()),
        Some(_) => {}
    }
    if let Some(since) = &r.since {
        match (parse_rfc3339(since), at) {
            (None, _) => out.push("since must be an RFC 3339 time".into()),
            (Some(since), Some(at)) if since >= at => out.push("since must be before at".into()),
            (Some(since), Some(at))
                if at.duration_since(since) > jiff::SignedDuration::from_hours(LONGEST_HOURS) =>
            {
                out.push(format!(
                    "since must be at most {LONGEST_HOURS} hours before at"
                ));
            }
            _ => {}
        }
    }
    match (r.volume_ml, &r.not_measured_because) {
        (Some(_), Some(_)) => {
            out.push("volume_ml: give it, or why it was not measured, not both".into());
        }
        (None, None) => out.push("volume_ml, or why it was not measured, is required".into()),
        (Some(ml), None) if tenths(ml).is_none() => out.push(format!(
            "volume_ml must be from 0 to {LARGEST_ML}, to one decimal"
        )),
        _ => {}
    }
    if r.volume_ml.is_some() != r.how.is_some() {
        out.push("how is required with an amount, and only then".into());
    }
    if matches!(r.route, Route::OtherIn | Route::OtherOut) && r.note.is_none() {
        out.push("note must name the route when it is another one".into());
    }
    out
}

/// What a list amounts to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Summary {
    /// `not-recorded` when nothing stands. It is never a balance of zero.
    pub state: &'static str,
    /// Entries that stand.
    pub entries: usize,
}

/// What the entries that stand amount to. It adds nothing up: a total is only ever of a period, by [`balance`].
#[must_use]
pub fn summarise<'a>(all: impl Iterator<Item = &'a FluidRecord>) -> Summary {
    let entries = all.filter(|r| r.status == Status::Recorded).count();
    Summary {
        state: if entries == 0 {
            "not-recorded"
        } else {
            "recorded"
        },
        entries,
    }
}

/// One side of the chart over a period.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Side {
    /// Entries with an amount.
    pub amounts: usize,
    /// Of those, how many were estimated.
    pub estimated: usize,
    /// Entries that say that nobody measured.
    pub not_measured: usize,
    /// The sum of the amounts. `None` when there is no amount, never zero.
    pub total_ml: Option<f64>,
}

/// How far the numbers of a period can be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum State {
    /// Nothing is recorded. It is not a balance of zero.
    NotRecorded,
    /// Something is known to be missing, or cannot be placed. See the counts.
    Partial,
    /// Both sides have amounts and nothing is known to be missing. What nobody wrote down is not known here.
    AsRecorded,
}

/// What the entries of a period amount to.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Balance {
    /// How far the numbers can be read.
    pub state: State,
    /// What went in.
    pub intake: Side,
    /// What came out.
    pub output: Side,
    /// In less out. `None` unless both sides have a total.
    pub balance_ml: Option<f64>,
    /// Entries whose time lies on both sides of an end of the period. Each is counted whole in the period in which it ended,
    /// so the periods on both sides of that end are partial.
    pub across_an_end: usize,
    /// Entries that could not be placed or added up. They are counted nowhere else.
    pub not_readable: usize,
}

#[derive(Default)]
struct Sum {
    amounts: usize,
    estimated: usize,
    not_measured: usize,
    tenths: i32,
}

impl Sum {
    /// Add one entry, or `None` when its amount cannot be added.
    fn add(&mut self, r: &FluidRecord) -> Option<()> {
        let Some(ml) = r.volume_ml else {
            self.not_measured = self.not_measured.checked_add(1)?;
            return Some(());
        };
        let total = self.tenths.checked_add(tenths(ml)?)?;
        let amounts = self.amounts.checked_add(1)?;
        // An amount that does not say how it was got is not called measured.
        let estimated = self
            .estimated
            .checked_add(usize::from(r.how != Some(How::Measured)))?;
        (self.tenths, self.amounts, self.estimated) = (total, amounts, estimated);
        Some(())
    }

    fn total(&self) -> Option<i32> {
        (self.amounts > 0).then_some(self.tenths)
    }

    fn side(&self) -> Side {
        Side {
            amounts: self.amounts,
            estimated: self.estimated,
            not_measured: self.not_measured,
            total_ml: self.total().map(millilitres),
        }
    }
}

/// What the entries amount to from `start` to `end`. An amount belongs to the period in which it ended: a bag emptied at eight
/// closes the hour before eight, so the moment `start` is outside and the moment `end` is inside. An entry in error counts for
/// nothing. `None` when the period does not begin before it ends.
#[must_use]
pub fn balance<'a>(
    entries: impl Iterator<Item = &'a FluidRecord>,
    start: Timestamp,
    end: Timestamp,
) -> Option<Balance> {
    if start >= end {
        return None;
    }
    let (mut intake, mut output) = (Sum::default(), Sum::default());
    let (mut across, mut unreadable) = (0_usize, 0_usize);
    for r in entries.filter(|r| r.status == Status::Recorded) {
        let since = r.since.as_deref().map(parse_rfc3339);
        let (Some(at), Some(since)) = (
            parse_rfc3339(&r.at),
            since.map_or(Some(None), |read| read.map(Some)),
        ) else {
            unreadable = unreadable.checked_add(1)?;
            continue;
        };
        let inside = at > start && at <= end;
        let crosses = |edge: Timestamp| since.is_some_and(|since| since < edge && at > edge);
        if crosses(start) && inside || crosses(end) {
            across = across.checked_add(1)?;
        }
        if inside {
            let side = match r.route.direction() {
                Direction::In => &mut intake,
                Direction::Out => &mut output,
            };
            if side.add(r).is_none() {
                unreadable = unreadable.checked_add(1)?;
            }
        }
    }
    let both = intake.total().zip(output.total());
    let gaps = [intake.not_measured, output.not_measured, across, unreadable];
    let nothing = both.is_none() && intake.amounts == 0 && output.amounts == 0;
    let state = if gaps.iter().any(|n| *n > 0) {
        State::Partial
    } else if nothing {
        State::NotRecorded
    } else if both.is_none() {
        State::Partial
    } else {
        State::AsRecorded
    };
    Some(Balance {
        state,
        intake: intake.side(),
        output: output.side(),
        balance_ml: both.and_then(|(i, o)| i.checked_sub(o)).map(millilitres),
        across_an_end: across,
        not_readable: unreadable,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    type Change = fn(&mut FluidRecord);

    fn t(text: &str) -> Timestamp {
        parse_rfc3339(text).expect("a time")
    }
    fn hour(h: u32) -> String {
        format!("2026-12-24T{h:02}:00:00Z")
    }
    fn entry(h: u32, route: Route, ml: f64) -> FluidRecord {
        FluidRecord {
            at: hour(h),
            since: None,
            route,
            volume_ml: Some(ml),
            how: Some(How::Measured),
            not_measured_because: None,
            note: None,
            status: Status::Recorded,
        }
    }
    fn unmeasured(h: u32, route: Route) -> FluidRecord {
        FluidRecord {
            volume_ml: None,
            how: None,
            not_measured_because: Some("the bag leaked".into()),
            ..entry(h, route, 0.0)
        }
    }
    fn day(entries: &[FluidRecord]) -> Balance {
        balance(entries.iter(), t(&hour(8)), t(&hour(20))).expect("a period")
    }

    #[test]
    fn a_seeded_chart_adds_up_exactly() {
        let b = day(&[
            entry(9, Route::Mouth, 200.1),
            entry(10, Route::Vein, 500.2),
            entry(12, Route::FeedingTube, 0.3),
            entry(13, Route::Urine, 350.4),
            entry(14, Route::Drain, 20.5),
        ]);
        assert_eq!(b.state, State::AsRecorded);
        assert_eq!(b.intake.total_ml, Some(700.6));
        assert_eq!(b.output.total_ml, Some(370.9));
        assert_eq!(b.balance_ml, Some(329.7));
        assert_eq!((b.intake.amounts, b.output.amounts), (3, 2));
    }

    #[test]
    fn nothing_recorded_is_not_zero() {
        let b = day(&[]);
        assert_eq!(b.state, State::NotRecorded);
        assert_eq!(
            (b.intake.total_ml, b.output.total_ml, b.balance_ml),
            (None, None, None)
        );
    }

    #[test]
    fn one_side_alone_gives_no_balance_and_is_partial() {
        for route in [Route::Mouth, Route::Urine] {
            let b = day(&[entry(9, route, 100.0)]);
            assert_eq!((b.state, b.balance_ml), (State::Partial, None));
        }
    }

    #[test]
    fn a_measured_zero_is_a_finding_and_counts() {
        let b = day(&[entry(9, Route::Mouth, 100.0), entry(10, Route::Urine, 0.0)]);
        assert_eq!(b.output.total_ml, Some(0.0));
        assert_eq!((b.state, b.balance_ml), (State::AsRecorded, Some(100.0)));
    }

    #[test]
    fn an_amount_nobody_measured_makes_the_period_partial_and_adds_nothing() {
        let whole = [entry(9, Route::Mouth, 100.0), entry(10, Route::Urine, 40.0)];
        let mut gap = whole.to_vec();
        gap.push(unmeasured(11, Route::Urine));
        let b = day(&gap);
        assert_eq!(b.state, State::Partial);
        assert_eq!((b.output.not_measured, b.output.amounts), (1, 1));
        assert_eq!(b.balance_ml, Some(60.0));
        // On its own it is no total, and it is not "nothing recorded" either: somebody recorded a gap.
        let alone = day(&[unmeasured(11, Route::Urine)]);
        assert_eq!((alone.state, alone.output.total_ml), (State::Partial, None));
    }

    #[test]
    fn an_entry_in_error_counts_for_nothing() {
        let wrong = FluidRecord {
            status: Status::EnteredInError,
            ..entry(9, Route::Mouth, 100.0)
        };
        assert_eq!(day(&[wrong]), day(&[]));
    }

    #[test]
    fn a_moment_belongs_to_one_period_only() {
        let edge = [entry(12, Route::Mouth, 100.0)];
        let before = balance(edge.iter(), t(&hour(8)), t(&hour(12))).expect("a period");
        let after = balance(edge.iter(), t(&hour(12)), t(&hour(16))).expect("a period");
        assert_eq!(before.intake.total_ml, Some(100.0));
        assert_eq!(after.state, State::NotRecorded);
    }

    #[test]
    fn an_amount_gathered_across_an_end_is_counted_once_and_marks_both_periods() {
        let infusion = FluidRecord {
            since: Some(hour(10)),
            ..entry(14, Route::Vein, 400.0)
        };
        let all = [
            infusion,
            entry(11, Route::Urine, 10.0),
            entry(13, Route::Urine, 10.0),
        ];
        let before = balance(all.iter(), t(&hour(8)), t(&hour(12))).expect("a period");
        let after = balance(all.iter(), t(&hour(12)), t(&hour(16))).expect("a period");
        let later = balance(all.iter(), t(&hour(16)), t(&hour(20))).expect("a period");
        assert_eq!((before.across_an_end, before.state), (1, State::Partial));
        assert_eq!(before.intake.total_ml, None);
        assert_eq!((after.across_an_end, after.state), (1, State::Partial));
        assert_eq!(after.intake.total_ml, Some(400.0));
        assert_eq!((later.across_an_end, later.state), (0, State::NotRecorded));
        // One that ends at the end of the period, and one that begins at its start, are whole.
        let whole = balance(all.iter(), t(&hour(10)), t(&hour(14))).expect("a period");
        assert_eq!((whole.across_an_end, whole.state), (0, State::AsRecorded));
    }

    #[test]
    fn what_cannot_be_read_is_said_and_never_left_out_in_silence() {
        let mut lost = entry(9, Route::Mouth, 100.0);
        lost.at = "yesterday".into();
        let mut begun = entry(9, Route::Mouth, 100.0);
        begun.since = Some("earlier".into());
        for bad in [lost, begun, entry(9, Route::Mouth, f64::NAN)] {
            let b = day(&[bad]);
            assert_eq!((b.not_readable, b.state), (1, State::Partial));
            assert_eq!(b.intake.total_ml, None);
        }
    }

    #[test]
    fn an_estimate_and_an_amount_of_unknown_origin_are_not_called_measured() {
        let mut guess = entry(9, Route::Mouth, 100.0);
        guess.how = Some(How::Estimated);
        let mut unsaid = entry(10, Route::Mouth, 100.0);
        unsaid.how = None;
        assert_eq!(day(&[guess, unsaid]).intake.estimated, 2);
    }

    #[test]
    fn a_list_with_nothing_that_stands_is_not_recorded_and_the_status_words_are_the_serde_words() {
        let good = entry(9, Route::Mouth, 100.0);
        let wrong = FluidRecord {
            status: Status::EnteredInError,
            ..good.clone()
        };
        assert_eq!(summarise([wrong.clone()].iter()).state, "not-recorded");
        let some = summarise([wrong, good].iter());
        assert_eq!((some.state, some.entries), ("recorded", 1));
        for s in Status::ALL {
            assert_eq!(serde_json::json!(s), s.as_str());
            assert_eq!(Status::parse(s.as_str()), Some(s));
        }
        assert_eq!(Status::parse("complete"), None);
    }

    #[test]
    fn no_period_that_ends_before_it_begins() {
        assert_eq!(balance([].iter(), t(&hour(9)), t(&hour(9))), None);
        assert_eq!(balance([].iter(), t(&hour(9)), t(&hour(8))), None);
    }

    #[test]
    fn periods_side_by_side_add_up_to_the_whole() {
        let all: Vec<_> = (1..=20)
            .map(|h| {
                let route = Route::ALL[usize::try_from(h).expect("small") % Route::ALL.len()];
                entry(h, route, f64::from(h) + 0.1)
            })
            .collect();
        let total = |a: u32, b: u32| {
            let b = balance(all.iter(), t(&hour(a)), t(&hour(b))).expect("a period");
            [b.intake, b.output].map(|s| s.total_ml.map_or(0, |ml| tenths(ml).expect("tenths")))
        };
        for cut in 1..23 {
            let (first, second, whole) = (total(0, cut), total(cut, 23), total(0, 23));
            assert_eq!([first[0] + second[0], first[1] + second[1]], whole, "{cut}");
        }
    }

    #[test]
    fn a_good_entry_has_no_problems_and_a_bad_one_names_each() {
        let now = t(&hour(20));
        let bag = FluidRecord {
            since: Some("2026-12-23T12:00:00Z".into()),
            ..entry(12, Route::Urine, LARGEST_ML)
        };
        for good in [
            bag,
            unmeasured(20, Route::Stool),
            entry(9, Route::Mouth, 0.0),
        ] {
            assert_eq!(validate(&good, now), Vec::<String>::new());
        }
        let base = || entry(9, Route::Mouth, 100.0);
        let bad = |change: Change| {
            let mut r = base();
            change(&mut r);
            validate(&r, now).join("; ")
        };
        let cases: [(Change, &str); 15] = [
            (|r| r.at = "noon".into(), "at must be an RFC 3339 time"),
            (|r| r.at = hour(21), "in the future"),
            (|r| r.since = Some("x".into()), "since must be an RFC 3339"),
            (|r| r.since = Some(r.at.clone()), "since must be before at"),
            (
                |r| r.since = Some("2026-12-23T08:59:59Z".into()),
                "at most 24 hours",
            ),
            (
                |r| r.volume_ml = None,
                "or why it was not measured, is required",
            ),
            (|r| r.not_measured_because = Some("x".into()), "not both"),
            (|r| r.volume_ml = Some(-0.1), "from 0 to 20000"),
            (|r| r.volume_ml = Some(LARGEST_ML + 0.1), "from 0 to 20000"),
            (|r| r.volume_ml = Some(1.25), "to one decimal"),
            (|r| r.volume_ml = Some(f64::NAN), "from 0 to 20000"),
            (|r| r.how = None, "how is required"),
            (|r| r.route = Route::OtherOut, "note must name the route"),
            (|r| r.note = Some(" ".into()), "note must not be blank"),
            (
                |r| r.note = Some("x".repeat(TEXT_LIMIT + 1)),
                "note must be up to 500",
            ),
        ];
        for (change, says) in cases {
            assert!(bad(change).contains(says), "{says}: {}", bad(change));
        }
    }

    #[test]
    fn the_words_are_these_and_an_unknown_field_is_refused() {
        let words: Vec<String> = Route::ALL
            .iter()
            .map(|r| serde_json::to_string(r).expect("a word"))
            .collect();
        assert_eq!(
            words.join(" "),
            r#""mouth" "feeding-tube" "vein" "other-in" "urine" "stool" "vomit" "drain" "stomach" "other-out""#
        );
        let text = serde_json::to_string(&unmeasured(9, Route::Urine)).expect("json");
        assert!(!text.contains("volume_ml"), "{text}");
        assert_eq!(
            serde_json::from_str::<FluidRecord>(&text).expect("read back"),
            unmeasured(9, Route::Urine)
        );
        let more = text.replacen('{', "{\"total\":1,", 1);
        assert!(serde_json::from_str::<FluidRecord>(&more).is_err());
    }

    #[test]
    fn a_note_may_be_exactly_the_limit() {
        let mut r = entry(9, Route::Mouth, 100.0);
        r.note = Some("x".repeat(TEXT_LIMIT));
        assert_eq!(validate(&r, t(&hour(12))), Vec::<String>::new());
    }
}
