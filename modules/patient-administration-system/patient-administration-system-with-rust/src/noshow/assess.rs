//! Part of [`super`]: assess.

use super::*;
use crate::db::row::RowExt;
use crate::db::sql::{Conn, Stmt};

/// Limit the number of stale assessments per pass. Current rows take no places.
const DAILY_ASSESSMENTS: i64 = 20_000;

impl NoShowService {
    #[expect(
        clippy::as_conversions,
        clippy::cast_precision_loss,
        reason = "RCA-CONV-4: the lead time is a span of seconds between two dates, under 6.4e11, far below 2^53"
    )]
    #[expect(
        clippy::float_arithmetic,
        reason = "RCA-FLT-2: a lead time in seconds shown in days"
    )]
    pub(super) async fn inputs_for(
        &self,
        appointment_id: Uuid,
    ) -> Result<Option<(Uuid, Inputs, Timestamp)>> {
        let tz = crate::inbound::messages::timezone()?;
        let Some(r) = self
            .db
            .one(Stmt::new("SELECT a.person_id, a.start_datetime, a.created_at, a.updated_at, d.age_band, \
                   (SELECT count(*) FROM appointments p WHERE p.person_id = a.person_id AND p.id <> a.id \
                      AND p.deleted_at IS NULL AND p.start_datetime < now() AND p.status = 'no_show')::bigint AS missed, \
                   (SELECT count(*) FROM appointments p WHERE p.person_id = a.person_id AND p.id <> a.id \
                      AND p.deleted_at IS NULL AND p.start_datetime < now() AND p.status IN ('fulfilled','arrived'))::bigint AS attended \
                 FROM appointments a LEFT JOIN person_demographics d ON d.person_id = a.person_id \
                 WHERE a.id = $1 AND a.deleted_at IS NULL AND a.status = 'booked' AND a.start_datetime > now()",
                [appointment_id.into()],
            ))
.await?
        else {
            return Ok(None);
        };
        let start: Timestamp = r.col("start_datetime")?;
        let created: Timestamp = r.col("created_at")?;
        let updated: Timestamp = r.col("updated_at")?;
        let local = start.to_zoned_datetime(tz.clone());
        Ok(Some((
            r.col("person_id")?,
            Inputs {
                past_missed: r.col("missed")?,
                past_attended: r.col("attended")?,
                lead_days: (start.duration_since(created).as_secs() as f64 / 86_400.0).max(0.0),
                age_band: r.col("age_band")?,
                weekday: usize::try_from(local.weekday().to_monday_zero_offset())
                    .map_err(|_| Error::internal("weekday is out of range"))?,
                hour: u32::try_from(local.hour()).unwrap_or(0),
            },
            updated,
        )))
    }

    /// Score one booked appointment, once a day (a rerun the same day changes nothing unless the appointment
    /// changed). Preserve a prediction after the appointment ends.
    pub async fn assess(&self, appointment_id: Uuid) -> Result<Shown> {
        self.require_active().await?;
        let now = Timestamp::now();
        if let Some(existing) = self.stored(appointment_id).await? {
            let row = self
                .db
                .one(Stmt::new("SELECT (a.status <> 'booked' OR a.start_datetime <= now() OR (n.computed_on = $2 AND a.updated_at <= n.computed_at)) AS current \
                     FROM noshow_assessments n JOIN appointments a ON a.id = n.appointment_id WHERE n.appointment_id = $1",
                    [appointment_id.into(), now.to_zoned_datetime(jiff::tz::TimeZone::UTC).date().into()],
                ))
.await?;
            let current = row
                .map(|r| r.col::<Option<bool>>("current"))
                .transpose()?
                .flatten();
            if current == Some(true) {
                return Ok(existing);
            }
        }
        let (_, inputs, updated) = self
            .inputs_for(appointment_id)
            .await?
            .ok_or_else(|| Error::not_found(format!("appointment {appointment_id}")))?;
        let a = compute(&inputs, &Weights::from_env()?);
        self.db
            .run(Stmt::new("INSERT INTO noshow_assessments (appointment_id, probability, factors, sample_size, model_version, computed_at, computed_on) \
                 SELECT $1,$2,$3,$4,$5,$6,$7 FROM appointments WHERE id = $1 AND updated_at = $8 \
                   AND status = 'booked' AND deleted_at IS NULL AND start_datetime > now() AND start_datetime > $6 \
                 FOR UPDATE ON CONFLICT (appointment_id) DO UPDATE SET probability = $2, factors = $3, \
                 sample_size = $4, model_version = $5, computed_at = $6, computed_on = $7",
                [
                    appointment_id.into(),
                    a.probability.into(),
                    patient_administration_system_domain::jsonx::snapshot(&a.factors).into(),
                    crate::arith::narrow::<i32, _>("sample size", a.sample_size)?.into(),
                    model_version()?.into(),
                    now.into(),
                    now.to_zoned_datetime(jiff::tz::TimeZone::UTC).date().into(),updated.into(),
                ],
            ))
.await?;
        self.stored(appointment_id)
            .await?
            .ok_or_else(|| Error::conflict("appointment changed during assessment"))
    }

    pub(super) async fn stored(&self, appointment_id: Uuid) -> Result<Option<Shown>> {
        let medium = medium_threshold()?;
        let show_percent = percent_shown()?;
        self.db
            .one(Stmt::new("SELECT probability, factors, sample_size, model_version, computed_at, \
                   EXISTS (SELECT 1 FROM staff_call_tasks t WHERE t.appointment_id = noshow_assessments.appointment_id AND t.reason = 'high_risk') AS listed \
                 FROM noshow_assessments WHERE appointment_id = $1 AND model_version = $2 \
                 AND EXISTS (SELECT 1 FROM appointments a WHERE a.id=$1 AND a.deleted_at IS NULL AND computed_at < a.start_datetime)",
                [appointment_id.into(),model_version()?.into()],
            ))
.await?
            .map(|r| {
                let p: f64 = r.col("probability")?;
                let factors: serde_json::Value = r.col("factors")?;
                Ok(Shown {
                    appointment_id,
                    probability: p,
                    probability_percent: show_percent.then(|| crate::arith::percent(p)),
                    band: if r.col::<bool>("listed")? {
                        Band::High
                    } else {
                        band(p, medium)
                    },
                    // A stored factor list that does not read back is corrupt data: an error, not an empty list (RCA-IN-6).
                    factors: serde_json::from_value(factors)
                        .map_err(|e| Error::internal(format!("stored no-show factors do not read back: {e}")))?,
                    sample_size: i64::from(r.col::<i32>("sample_size")?),
                    model_version: r.col("model_version")?,
                    computed_at: r.col("computed_at")?,
                })
            })
            .transpose()
    }

    /// The stored assessments for these appointments, for a page that shows many at once. Read-only (it
    /// scores nothing, so a page load never does work); empty while the score is off or for appointments the
    /// daily pass has not reached.
    pub async fn for_appointments(&self, ids: &[Uuid]) -> Result<(bool, Vec<Shown>)> {
        if !self.status().await?.active || ids.is_empty() {
            return Ok((false, Vec::new()));
        }
        let ids: Vec<Uuid> = ids.iter().take(500).copied().collect();
        let visible = self.visible(&ids).await?;
        let mut out = Vec::new();
        for id in ids.iter().filter(|i| visible.contains(i)) {
            if let Some(s) = self.stored(*id).await? {
                out.push(s);
            }
        }
        Ok((true, out))
    }

    /// The assessment of a booked appointment, made now if it has none or is out of date.
    pub async fn for_appointment(&self, appointment_id: Uuid) -> Result<Shown> {
        self.assess(appointment_id).await
    }

    /// The same, for a person at the front desk: refused for a clinic still in shadow mode, where the
    /// probability is recorded to be checked but not shown.
    pub async fn for_staff(&self, appointment_id: Uuid) -> Result<Shown> {
        self.require_active().await?;
        if !self
            .visible(&[appointment_id])
            .await?
            .contains(&appointment_id)
        {
            return Err(Error::conflict(
                "this clinic is in shadow mode: the probability is being recorded and checked, not shown",
            ));
        }
        self.assess(appointment_id).await
    }

    /// Which of these appointments belong to a clinic that is live.
    pub(super) async fn visible(&self, ids: &[Uuid]) -> Result<std::collections::HashSet<Uuid>> {
        if ids.is_empty() {
            return Ok(Default::default());
        }
        let rows = self
            .db
            .all(Stmt::new(
                "SELECT a.id FROM appointments a JOIN slots sl ON sl.id = a.slot_id \
                 JOIN schedules sc ON sc.id = sl.schedule_id \
                 JOIN noshow_rollout r ON r.service_type = sc.service_type AND r.stage = 'live' \
                 WHERE a.id = ANY($1)",
                [ids.to_vec().into()],
            ))
            .await?;
        rows.iter().map(|r| r.col::<Uuid>("id")).collect()
    }

    /// An inactive model has no work. Any error must reach the job lease recorder.
    pub async fn scheduled_pass(&self) -> Result<()> {
        if !self.status().await?.active {
            tracing::info!(target: "pas::noshow", "no-show model inactive");
            return Ok(());
        }
        let n = self.recalculate_all(&UserContext::system()).await?;
        tracing::info!(target: "pas::noshow", assessed = n, "no-show pass complete");
        Ok(())
    }

    /// The daily job: assess the booked appointments still to come, soonest first and up to
    /// `DAILY_ASSESSMENTS`. Idempotent within a day. Who asked is audited before anything is assessed.
    pub async fn recalculate_all(&self, ctx: &UserContext) -> Result<usize> {
        self.recalculate_batch(ctx, DAILY_ASSESSMENTS).await
    }

    /// Recalculate at most one batch. The next tick selects the remaining stale rows.
    pub async fn recalculate_batch(&self, ctx: &UserContext, limit: i64) -> Result<usize> {
        if !(1..=DAILY_ASSESSMENTS).contains(&limit) {
            return Err(Error::validation("invalid assessment batch size"));
        }
        self.require_active().await?;
        AuditLogRepository::log(
            &self.db,
            "noshow",
            Uuid::nil(),
            "recalculate",
            None,
            None,
            ctx,
        )
        .await?;
        let ids = self
            .db
            .all(Stmt::new("SELECT a.id, count(*) OVER () AS pending
                 FROM appointments a LEFT JOIN noshow_assessments n ON n.appointment_id=a.id
                 WHERE a.status='booked' AND a.deleted_at IS NULL AND a.start_datetime > now()
                   AND (n.appointment_id IS NULL OR n.model_version <> $2 OR n.computed_on <> (now() AT TIME ZONE 'UTC')::date
                        OR n.computed_at < a.updated_at OR n.computed_at >= a.start_datetime)
                 ORDER BY a.start_datetime,a.id LIMIT $1",
                [limit.into(),model_version()?.into()],
            )).await?;
        let n = ids.len();
        if let Some(row) = ids.first() {
            let pending: i64 = row.col("pending")?;
            if pending > limit {
                let outstanding = pending.checked_sub(limit).ok_or_else(|| {
                    Error::internal("invalid count of outstanding no-show assessments")
                })?;
                tracing::warn!(
                    limit,
                    outstanding,
                    "no-show assessments waiting for the next pass"
                );
            }
        }
        // One appointment that cannot be assessed must not hold back the rest, or the call list (FR-39). The pass
        // goes on, and then reports the first failure so that the job is recorded as failed.
        let mut failures = Vec::new();
        for r in ids {
            let id = r.col::<Uuid>("id")?;
            if let Err(e) = self.assess(id).await {
                tracing::warn!(target: "pas::noshow", appointment_id = %id, error = %e, "no-show assessment failed");
                failures.push(e);
            }
        }
        self.refresh_call_list().await?;
        let failed = failures.len();
        if let Some(first) = failures.into_iter().next() {
            tracing::error!(target: "pas::noshow", failed, of = n, "no-show pass finished with failures");
            return Err(first);
        }
        Ok(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn visible_returns_empty_for_empty_id_slice() {
        let pool = sqlx::postgres::PgPoolOptions::new()
            .connect_lazy("postgres://pas:pas@localhost:5432/pas")
            .expect("lazy pool");
        pool.close().await;
        let svc = NoShowService::new(pool);
        assert!(svc.visible(&[]).await.expect("empty").is_empty());
    }
}
