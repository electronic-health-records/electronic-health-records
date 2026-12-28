//! Mapping a patient's raw text reply to an appointment (PILOT-4).
//!
//! A carrier posts what arrived: the sender's number, the words, the carrier's message id. This module
//! decides what the patient meant ([`parser`]), which appointment they meant, applies the change through
//! the write-back service, and returns the text to send back ([`messages`], English and Welsh).
//!
//! **Which appointment.** The number is matched to the one patient whose profile holds it. Their
//! candidates are the appointments still to come that we sent a text-channel reminder for in the last
//! 14 days: a reply answers a reminder. Exactly one candidate: act on it. Several: ask "which?" and
//! remember the question for 30 minutes, so the next message (a number) completes it. None: say so.
//!
//! **What it will not do.**
//! - It never acts on a message it half understands (see the parser).
//! - It never acts for a number shared by two patients, or one it cannot match: those, and every
//!   reschedule request, go on a staff list. Replying would tell a stranger something about a patient.
//! - A reschedule reply never cancels anything: the appointment stands until a person moves it.
//! - STOP is always acted on, even from an unknown or shared number: it opts the number (and the person,
//!   if known) out of that channel (`communication::consent`), and START lifts it.
//!
//! Every inbound text is kept in `inbound_texts`, keyed by carrier and message id (AD-101).

pub use patient_administration_system_domain::inbound::{
    INTENT_WORDS, InboundOutcome, StaffItem, TextOutcome, messages, parser,
};

use crate::db::row::RowExt;
use crate::db::sql::{Conn, Pool, Stmt, Transact, Txn};
use std::sync::Arc;

use jiff::{SignedDuration, Timestamp};
use serde::Deserialize;
use uuid::Uuid;

use crate::config::env;
use crate::contact::normalise_e164;
use crate::db::repositories::appointment::AppointmentRepository;
use crate::db::repositories::audit::{AuditLogRepository, UserContext};
use crate::models::appointment::Appointment;
use crate::rebooking::RebookService;
use crate::writeback::{PostCommit, ReplyAction, ReplyRequest, ReplyStatus, WriteBackService};
use crate::{Error, Result};
use messages::{Kind, Lang};
use parser::Intent;

/// How long an "which appointment?" question waits for its answer.
pub const QUESTION_TTL_MINUTES: i64 = 30;
/// A reply answers a reminder sent within this many days.
pub const REMINDER_WINDOW_DAYS: i64 = 14;
/// FR-285. Bound the personal text kept and returned per staff item.
const MAX_BODY: usize = 4_096;
/// Do not extend automatic booking or opt-in actions to previously rejected texts.
const AUTOMATIC_ACTION_LIMIT: usize = 1_000;
const MAX_CANDIDATES: usize = 9;

#[derive(Debug, Clone, Deserialize, utoipa::ToSchema)]
pub struct InboundText {
    /// A retry uses the same message ID and carrier. Other carriers can reuse this ID.
    pub message_id: String,
    pub from: String,
    /// The full message. Up to 4,096 characters are retained. Check body_complete on the receipt.
    pub body: String,
    /// Carrier label for submissions without a carrier credential. The verified carrier takes precedence.
    #[serde(default)]
    pub carrier: Option<String>,
    /// The channel it arrived on: `sms` (the default), `whatsapp` or `apple_messages`. A STOP stops
    /// that channel.
    #[serde(default)]
    pub channel: Option<String>,
    #[serde(default, deserialize_with = "crate::entry_time::optional")]
    pub received_at: Option<Timestamp>,
}

/// FR-45, FR-47, FR-285. Always parse the original, never a stored prefix.
/// PostgreSQL cannot store NUL. Replace it visibly and flag the copy before
/// making a decision. A recognised opt-out still holds for the number.
fn prepare_body(input: &str) -> (String, bool, Intent) {
    let count = input.chars().count();
    let has_nul = input.contains('\0');
    let intent = match parser::parse(input) {
        stop @ (Intent::Stop | Intent::StopSurveys) => stop,
        _ if has_nul || count > AUTOMATIC_ACTION_LIMIT => Intent::Unknown,
        other => other,
    };
    let body = input
        .chars()
        .take(MAX_BODY)
        .map(|ch| {
            if ch == '\0' {
                char::REPLACEMENT_CHARACTER
            } else {
                ch
            }
        })
        .collect();
    (body, !has_nul && count <= MAX_BODY, intent)
}

pub struct InboundService {
    db: Pool,
    writeback: Arc<WriteBackService>,
    /// When set, a "different time" reply is answered with real alternative times (CAP-5) instead of being
    /// left for a person.
    rebooking: Option<Arc<crate::rebooking::RebookService>>,
    default_country_code: Option<String>,
    help_line: Option<String>,
}

/// One carrier delivery. All decisions and writes use the receipt's connection (FR-287).
struct Delivery<'db, 'svc> {
    db: &'db Txn,
    help_line: Option<&'svc str>,
    rebooking: Option<&'svc RebookService>,
    after: Option<Box<AfterCommit<'svc>>>,
}

enum AfterCommit<'a> {
    Reply(PostCommit),
    Rebooked(&'a RebookService, Appointment, Appointment),
}

struct Decision {
    intent: Intent,
    outcome: TextOutcome,
    person_id: Option<Uuid>,
    appointment_id: Option<Uuid>,
    candidates: Option<Vec<Uuid>>,
    pending_intent: Option<&'static str>,
    reply_text: Option<String>,
    lang: Option<Lang>,
}

/// Who is texting, once the number matches exactly one person.
struct Who {
    person: Uuid,
    lang: Lang,
    tz: jiff::tz::TimeZone,
}

/// A confirm or cancel text, resolved to one appointment, ready to apply.
#[derive(Clone, Copy)]
struct Reply<'a> {
    message_id: &'a str,
    carrier: &'a str,
    intent: Intent,
    action: Intent,
    appointment_id: Uuid,
    now: Timestamp,
}

/// What `target_of` found: an answer to send now, or the action and appointment to apply.
enum Target {
    Answer(Decision),
    Act(Intent, Option<Uuid>),
}

/// A decision that matched no appointment.
fn blank(
    intent: Intent,
    outcome: TextOutcome,
    person_id: Option<Uuid>,
    reply_text: Option<String>,
    lang: Option<Lang>,
) -> Decision {
    Decision {
        intent,
        outcome,
        person_id,
        appointment_id: None,
        candidates: None,
        pending_intent: None,
        reply_text,
        lang,
    }
}

/// A decision about one appointment, with its reply.
fn done(
    intent: Intent,
    who: &Who,
    outcome: TextOutcome,
    reply: String,
    appointment_id: Uuid,
) -> Decision {
    Decision {
        intent,
        outcome,
        person_id: Some(who.person),
        appointment_id: Some(appointment_id),
        candidates: None,
        pending_intent: None,
        reply_text: Some(reply),
        lang: Some(who.lang),
    }
}

use crate::reply_links::ConsumedAction;

impl InboundService {
    pub fn new(db: Pool, writeback: Arc<WriteBackService>) -> Self {
        Self {
            db,
            writeback,
            rebooking: None,
            default_country_code: env::text("PAS_DEFAULT_COUNTRY_CODE"),
            help_line: env::text("PAS_HELP_LINE"),
        }
    }

    pub fn with_rebooking(mut self, rebooking: Arc<crate::rebooking::RebookService>) -> Self {
        self.rebooking = Some(rebooking);
        self
    }

    pub async fn handle(&self, text: InboundText, ctx: &UserContext) -> Result<InboundOutcome> {
        let message_id = text.message_id.trim().to_string();
        if message_id.is_empty()
            || message_id.chars().count() > 200
            || message_id.chars().any(char::is_control)
        {
            return Err(Error::validation(
                "message_id must be 1 to 200 characters with no control characters",
            ));
        }
        let from = normalise_e164(&text.from, self.default_country_code.as_deref())?;
        let key = crate::writeback::carrier_key(ctx, text.carrier.as_deref());
        let carrier = key.as_str();
        let txn = self.db.begin_txn().await?;
        // Serialize before deciding, including choices such as STOP which have no
        // inbound_replies row. A hash collision only makes unrelated texts wait.
        txn.run(Stmt::new(
            "SELECT pg_advisory_xact_lock(hashtext($1), hashtext($2))",
            [carrier.into(), message_id.as_str().into()],
        ))
        .await?;
        if let Some(stored) = Self::stored(&txn, &message_id, carrier, &from).await? {
            return Ok(stored);
        }
        let now = text
            .received_at
            .map_or_else(jiff::Timestamp::now, |t| t.min(Timestamp::now()));
        let (body, body_complete, intent) = prepare_body(&text.body);
        match text
            .channel
            .as_deref()
            .map(str::trim)
            .filter(|c| !c.is_empty())
        {
            None | Some("sms" | "whatsapp" | "apple_messages") => {}
            Some(_) => {
                return Err(Error::validation(
                    "channel must be sms, whatsapp or apple_messages",
                ));
            }
        };
        let mut delivery = Delivery {
            db: &txn,
            rebooking: self.rebooking.as_deref(),
            help_line: self.help_line.as_deref(),
            after: None,
        };
        let d = delivery
            .decide(&message_id, &from, intent, carrier, now, ctx)
            .await?;

        let id = Uuid::new_v4();
        let inserted = txn
            .run(Stmt::new("INSERT INTO inbound_texts (id, message_id, carrier, from_e164, body, received_at, person_id, intent, outcome, \
                   appointment_id, candidates, pending_intent, reply_text, carrier_key, body_complete) \
                 VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15) ON CONFLICT (message_id, carrier_key) DO NOTHING",
                [
                    id.into(),
                    message_id.clone().into(),
                    text.carrier.clone().into(),
                    from.clone().into(),
                    body.into(),
                    now.into(),
                    d.person_id.into(),
                    d.intent.word().into(),
                    d.outcome.as_str().into(),
                    d.appointment_id.into(),
                    d.candidates.as_ref().map(|c| serde_json::json!(c)).into(),
                    d.pending_intent.map(String::from).into(),
                    d.reply_text.clone().into(),
                    carrier.into(),
                    body_complete.into(),
                ],
            ))
.await?;
        if inserted.rows_affected() == 0 {
            // Release the connection before reading the winner's outcome,
            // even if the pool has only one connection.
            txn.rollback().await?;
            return Self::stored(&self.db, &message_id, carrier, &from)
                .await?
                .ok_or_else(|| Error::internal("inbound text vanished"));
        }
        AuditLogRepository::log(
            &txn,
            "inbound_text",
            id,
            "received",
            None,
            Some(serde_json::json!({
                "intent": d.intent.word(), "outcome": d.outcome.as_str(), "body_complete": body_complete,
            })),
            ctx,
        )
        .await?;
        let after = delivery.after;
        txn.commit().await?;
        if let Some(notifications) = after {
            match *notifications {
                AfterCommit::Reply(post) => self.writeback.publish_after_commit(post).await,
                AfterCommit::Rebooked(service, old, new) => {
                    service.publish_rebooked(&old, &new).await
                }
            }
        }
        Ok(InboundOutcome {
            message_id,
            outcome: d.outcome,
            intent: d.intent.word().into(),
            reply_text: d.reply_text,
            language: d.lang.map(|l| l.code().into()),
            person_id: d.person_id,
            appointment_id: d.appointment_id,
            body_complete: Some(body_complete),
            duplicate: false,
        })
    }

    async fn stored(
        db: &impl Conn,
        message_id: &str,
        carrier: &str,
        from: &str,
    ) -> Result<Option<InboundOutcome>> {
        let row = db
            .one(Stmt::new("SELECT from_e164, intent, outcome, reply_text, person_id, appointment_id, body_complete FROM inbound_texts WHERE message_id = $1 AND carrier_key = $2",
                [message_id.into(), carrier.into()],
            ))
.await?;
        let Some(r) = row else { return Ok(None) };
        let was_from: String = r.col("from_e164")?;
        if was_from != from {
            return Err(Error::conflict(
                "message_id was already used for a message from a different number",
            ));
        }
        Ok(Some(InboundOutcome {
            message_id: message_id.into(),
            outcome: r.col::<String>("outcome")?.parse()?,
            intent: r.col("intent")?,
            reply_text: r.col("reply_text")?,
            language: None,
            person_id: r.col("person_id")?,
            appointment_id: r.col("appointment_id")?,
            body_complete: r.col("body_complete")?,
            duplicate: true,
        }))
    }
}

impl Delivery<'_, '_> {
    async fn persons_with_number(&self, from: &str) -> Result<Vec<Uuid>> {
        let rows = self
            .db
            .all(Stmt::new("SELECT person_id FROM patient_communication_profiles WHERE mobile_e164 = $1 LIMIT 3",
                [from.into()],
            ))
.await?;
        rows.iter().map(|r| r.col("person_id")).collect()
    }

    /// Appointments to come that a text-channel reminder was sent for recently, soonest first.
    async fn open_reminded(&self, person: Uuid) -> Result<Vec<(Uuid, Timestamp)>> {
        let rows = self
            .db
            .all(Stmt::new("SELECT a.id, a.start_datetime FROM appointments a \
                 WHERE a.person_id = $1 AND a.status = 'booked' AND a.deleted_at IS NULL AND a.start_datetime > now() \
                   AND EXISTS (SELECT 1 FROM generated_letters l WHERE l.appointment_id = a.id AND l.status = 'sent' \
                               AND l.channel IN ('sms','whatsapp','apple_messages') \
                               AND l.created_at > now() - ($2 || ' days')::interval) \
                 ORDER BY a.start_datetime LIMIT $3",
                [person.into(), REMINDER_WINDOW_DAYS.to_string().into(), crate::arith::narrow::<i64, _>("candidate limit", MAX_CANDIDATES)?.into()],
            ))
.await?;
        rows.iter()
            .map(|r| Ok((r.col("id")?, r.col("start_datetime")?)))
            .collect()
    }

    /// The unanswered question this number was last asked, if it is still fresh.
    async fn open_question(
        &self,
        from: &str,
        now: Timestamp,
    ) -> Result<Option<(Vec<Uuid>, String)>> {
        let row = self
            .db
            .one(Stmt::new("SELECT outcome, candidates, pending_intent, received_at FROM inbound_texts WHERE from_e164 = $1 \
                 ORDER BY received_at DESC, created_at DESC LIMIT 1",
                [from.into()],
            ))
.await?;
        let Some(r) = row else { return Ok(None) };
        let outcome: TextOutcome = r.col::<String>("outcome")?.parse()?;
        let at: Timestamp = r.col("received_at")?;
        if outcome != TextOutcome::Asked
            || now.duration_since(at) > SignedDuration::from_mins(QUESTION_TTL_MINUTES)
        {
            return Ok(None);
        }
        let cands: Option<serde_json::Value> = r.col("candidates")?;
        let pending: Option<String> = r.col("pending_intent")?;
        // No candidates stored means none were offered; stored candidates that do not read back are corrupt (RCA-IN-6).
        let ids: Vec<Uuid> = match cands {
            Some(v) => serde_json::from_value(v)
                .map_err(|e| Error::internal(format!("stored candidates do not read back: {e}")))?,
            None => Vec::new(),
        };
        Ok(pending.map(|p| (ids, p)))
    }

    async fn decide(
        &mut self,
        message_id: &str,
        from: &str,
        intent: Intent,
        carrier: &str,
        now: Timestamp,
        ctx: &UserContext,
    ) -> Result<Decision> {
        let persons = self.persons_with_number(from).await?;
        let single = match persons.as_slice() {
            [only] => Some(*only),
            _ => None,
        };
        let lang = match single {
            Some(p) => Some(Lang::from_preference(
                crate::contact::preferred_language(self.db, p)
                    .await?
                    .as_deref(),
            )),
            None => None,
        };

        if let Some(d) = self
            .keyword_decision(intent, from, single, lang, ctx)
            .await?
        {
            return Ok(d);
        }
        let Some(person) = single else {
            // Nobody, or more than one: say nothing, let staff see it.
            let outcome = if persons.is_empty() {
                TextOutcome::Unmatched
            } else {
                TextOutcome::AmbiguousNumber
            };
            return Ok(blank(intent, outcome, None, None, None));
        };
        let who = Who {
            person,
            lang: lang.unwrap_or(Lang::En),
            tz: messages::timezone()?,
        };

        // Work out what is being asked of which appointment.
        let (action, target) = match self.target_of(intent, from, now, &who, ctx).await? {
            Target::Answer(d) => return Ok(d),
            Target::Act(action, target) => (action, target),
        };
        let help = self.help_line;
        let (Some(appointment_id), true) = (target, action != Intent::Unknown) else {
            return Ok(blank(
                intent,
                TextOutcome::Unknown,
                Some(who.person),
                Some(messages::text(who.lang, Kind::Unknown, "", help)),
                Some(who.lang),
            ));
        };
        if action == Intent::Reschedule {
            return self.reschedule(intent, &who, appointment_id).await;
        }
        let reply = Reply {
            message_id,
            carrier,
            intent,
            action,
            appointment_id,
            now,
        };
        self.apply_reply(&reply, &who, ctx).await
    }

    /// START, STOP, STOP SURVEYS, START SURVEYS and HELP: answered whoever sends them. STOP is honoured against the number and (when we
    /// know who) the person, on every text-style channel whichever one the word arrived on; START lifts it.
    async fn keyword_decision(
        &self,
        intent: Intent,
        from: &str,
        single: Option<Uuid>,
        lang: Option<Lang>,
        ctx: &UserContext,
    ) -> Result<Option<Decision>> {
        use crate::communication::consent as c;
        let help = self.help_line;
        let (kind, outcome) = match intent {
            Intent::Start => {
                for ch in c::TEXT_CHANNELS {
                    self.choose(from, single, c::Choice::Resume(ch), ctx)
                        .await?;
                }
                (Kind::Started, TextOutcome::Start)
            }
            Intent::Stop => {
                for ch in c::TEXT_CHANNELS {
                    self.choose(from, single, c::Choice::Stop(ch), ctx).await?;
                }
                (Kind::Stop, TextOutcome::Stop)
            }
            // TSC-11: surveys only, held against the number and the person; appointment messages carry on.
            Intent::StopSurveys | Intent::StartSurveys => {
                use crate::models::communication::OptionalKind;
                let survey = OptionalKind::Survey;
                let choice = if intent == Intent::StopSurveys {
                    c::Choice::RefuseKind(survey)
                } else {
                    c::Choice::AcceptKind(survey)
                };
                self.choose(from, single, choice, ctx).await?;
                if intent == Intent::StopSurveys {
                    (Kind::SurveysStopped, TextOutcome::StopKind)
                } else {
                    (Kind::SurveysStarted, TextOutcome::StartKind)
                }
            }
            Intent::Help => (Kind::Help, TextOutcome::Help),
            _ => return Ok(None),
        };
        let reply = match lang {
            Some(l) => messages::text(l, kind, "", help),
            None => messages::bilingual(kind),
        };
        Ok(Some(blank(intent, outcome, single, Some(reply), lang)))
    }

    /// Hold a choice against the number it came from and, when we know who that is, the person. Each is audited.
    async fn choose(
        &self,
        from: &str,
        person: Option<Uuid>,
        choice: crate::communication::consent::Choice,
        ctx: &UserContext,
    ) -> Result<()> {
        use crate::communication::consent::{record_address_choice_tx, record_choice_tx};
        let source = crate::models::communication::OptOutSource::ReplyStop;
        record_address_choice_tx(self.db, from, choice, source, ctx).await?;
        if let Some(p) = person {
            record_choice_tx(self.db, p, choice, source, ctx).await?;
        }
        Ok(())
    }

    /// What a confirm, cancel, reschedule or numbered choice is about: either an answer to send now (a
    /// question back, or nothing open), or the action and the appointment it applies to.
    async fn target_of(
        &mut self,
        intent: Intent,
        from: &str,
        now: Timestamp,
        who: &Who,
        ctx: &UserContext,
    ) -> Result<Target> {
        let help = self.help_line;
        Ok(match intent {
            Intent::Choice(n) => match self.open_question(from, now).await? {
                Some((ids, pending)) if pending == "rebook" => Target::Answer(
                    self.take_rebook_choice(who, &ids, usize::from(n), intent, ctx)
                        .await?,
                ),
                Some((ids, pending)) if (1..=ids.len()).contains(&(usize::from(n))) => {
                    let a = match pending.as_str() {
                        "confirm" => Intent::Confirm,
                        "cancel" => Intent::Cancel,
                        _ => Intent::Reschedule,
                    };
                    Target::Act(
                        a,
                        usize::from(n)
                            .checked_sub(1)
                            .and_then(|i| ids.get(i))
                            .copied(),
                    )
                }
                _ => Target::Act(Intent::Unknown, None),
            },
            Intent::Confirm | Intent::Cancel | Intent::Reschedule => {
                let open = self.open_reminded(who.person).await?;
                match open.len() {
                    0 => Target::Answer(blank(
                        intent,
                        TextOutcome::NoOpenReminder,
                        Some(who.person),
                        Some(messages::text(who.lang, Kind::NoOpenReminder, "", help)),
                        Some(who.lang),
                    )),
                    1 => Target::Act(intent, open.first().map(|o| o.0)),
                    _ => {
                        let times: Vec<String> = open
                            .iter()
                            .map(|(_, at)| messages::when(*at, who.lang, who.tz.clone()))
                            .collect();
                        let pending = match intent {
                            Intent::Confirm => ConsumedAction::Confirm,
                            Intent::Cancel => ConsumedAction::Cancel,
                            _ => ConsumedAction::Reschedule,
                        }
                        .as_str();
                        Target::Answer(Decision {
                            intent,
                            outcome: TextOutcome::Asked,
                            person_id: Some(who.person),
                            appointment_id: None,
                            candidates: Some(open.iter().map(|(id, _)| *id).collect()),
                            pending_intent: Some(pending),
                            reply_text: Some(messages::ask(who.lang, &times)),
                            lang: Some(who.lang),
                        })
                    }
                }
            }
            _ => Target::Act(Intent::Unknown, None),
        })
    }

    /// A reschedule: offer real alternatives when they exist (nothing moves until the patient chooses one),
    /// otherwise a person finds the new time.
    async fn reschedule(
        &self,
        intent: Intent,
        who: &Who,
        appointment_id: Uuid,
    ) -> Result<Decision> {
        let help = self.help_line;
        let offer = if self.rebooking.is_some() {
            match RebookService::offer_on(self.db, appointment_id).await {
                Ok(offer) => Some(offer),
                Err(Error::NotFound(_) | Error::InvalidStateTransition(_) | Error::Conflict(_)) => {
                    None
                }
                Err(e) => return Err(e),
            }
        } else {
            None
        };
        if let Some(offer) = offer.filter(|o| !o.options.is_empty()) {
            let whens: Vec<String> = offer
                .options
                .iter()
                .map(|o| messages::when(o.starts_at, who.lang, who.tz.clone()))
                .collect();
            let mut ids = vec![appointment_id];
            ids.extend(offer.options.iter().map(|o| o.slot_id));
            return Ok(Decision {
                intent,
                outcome: TextOutcome::Asked,
                person_id: Some(who.person),
                appointment_id: Some(appointment_id),
                candidates: Some(ids),
                pending_intent: Some(ConsumedAction::Rebook.as_str()),
                reply_text: Some(messages::rebook_options(who.lang, &whens)),
                lang: Some(who.lang),
            });
        }
        let when = match AppointmentRepository::find_by_id(self.db, appointment_id).await? {
            Some(a) => messages::when(a.start_datetime, who.lang, who.tz.clone()),
            None => String::new(),
        };
        Ok(done(
            intent,
            who,
            TextOutcome::NeedsStaff,
            messages::text(who.lang, Kind::NeedsStaff, &when, help),
            appointment_id,
        ))
    }

    /// A confirm or a cancel, applied through the write-back path so a reply by text, link or API is one rule.
    async fn apply_reply(
        &mut self,
        reply: &Reply<'_>,
        who: &Who,
        ctx: &UserContext,
    ) -> Result<Decision> {
        let Reply {
            message_id,
            carrier,
            intent,
            action,
            appointment_id,
            now,
        } = *reply;
        let help = self.help_line;
        let req = ReplyRequest {
            message_id: message_id.to_string(),
            action: if action == Intent::Confirm {
                ReplyAction::Confirm
            } else {
                ReplyAction::Cancel
            },
            appointment_id,
            person_id: who.person,
            channel: Some("sms".into()),
            barrier_code: None,
            new_slot_id: None,
            modality: None,
            received_at: Some(now),
        };
        WriteBackService::validate(&req)?;
        let (result, post) =
            WriteBackService::decide_and_record(self.db, &req, ctx, carrier).await?;
        self.after = Some(Box::new(AfterCommit::Reply(post)));
        let when = result
            .appointment
            .as_ref()
            .map(|a| messages::when(a.start_datetime, who.lang, who.tz.clone()))
            // RCA-DECL-1: a result with no appointment has no time to show.
            .unwrap_or(String::new());
        let (outcome, text) =
            if result.reject_reason.as_deref() == Some(crate::writeback::HELD_FOR_STAFF) {
                (
                    TextOutcome::NeedsStaff,
                    messages::text(who.lang, Kind::HeldForCall, &when, help),
                )
            } else if result.status == ReplyStatus::Rejected {
                (
                    TextOutcome::Rejected,
                    messages::text(who.lang, Kind::Failed, "", help),
                )
            } else {
                let kind = if action == Intent::Confirm {
                    Kind::Confirmed
                } else {
                    Kind::Cancelled
                };
                (
                    TextOutcome::Applied,
                    messages::text(who.lang, kind, &when, help),
                )
            };
        Ok(done(intent, who, outcome, text, appointment_id))
    }

    /// The patient chose one of the times a "different time" reply offered. `ids` is the appointment followed
    /// by the offered slots. A slot taken meanwhile, or an offer that has lapsed, is said plainly and the
    /// appointment stays.
    async fn take_rebook_choice(
        &mut self,
        who: &Who,
        ids: &[Uuid],
        n: usize,
        intent: Intent,
        ctx: &UserContext,
    ) -> Result<Decision> {
        let help = self.help_line;
        let lang = who.lang;
        let person = who.person;
        let appointment_id = ids.first().copied();
        let mk = |outcome, reply: String| Decision {
            intent,
            outcome,
            person_id: Some(person),
            appointment_id,
            candidates: None,
            pending_intent: None,
            reply_text: Some(reply),
            lang: Some(lang),
        };
        let (Some(appt), Some(rebook), Some(slot)) = (
            appointment_id,
            self.rebooking,
            ids.get(n).filter(|_| n >= 1),
        ) else {
            return Ok(mk(
                TextOutcome::Unknown,
                messages::text(lang, Kind::Unknown, "", help),
            ));
        };
        let chosen = async {
            let offer_id = RebookService::standing_offer_on(self.db, appt)
                .await?
                .ok_or_else(|| Error::conflict("the offer has lapsed"))?;
            RebookService::choose_tx(self.db, appt, offer_id, *slot, None, ctx).await
        }
        .await;
        Ok(match chosen {
            Ok((old, new)) => {
                let when = messages::when(new.start_datetime, lang, who.tz.clone());
                self.after = Some(Box::new(AfterCommit::Rebooked(rebook, old, new)));
                mk(
                    TextOutcome::Applied,
                    messages::text(lang, Kind::Rebooked, &when, help),
                )
            }
            // rebook_tx rolls back its writes on refusal. A database failure
            // must instead abort the whole delivery so it can be retried.
            Err(
                Error::NotFound(_)
                | Error::Conflict(_)
                | Error::InvalidStateTransition(_)
                | Error::Validation(_),
            ) => mk(
                TextOutcome::Rejected,
                messages::text(lang, Kind::Failed, "", help),
            ),
            Err(e) => return Err(e),
        })
    }
}

impl InboundService {
    /// Replies needing attention, including incomplete or uncertain copies, oldest first.
    pub async fn staff_list(&self, rows: impl Into<crate::paging::Rows>) -> Result<Vec<StaffItem>> {
        let rows = rows.into();
        let rows = self
            .db
            .all(Stmt::new("SELECT id, received_at, outcome, intent, person_id, appointment_id, body, body_complete FROM inbound_texts \
                 WHERE handled_at IS NULL AND (body_complete IS NOT TRUE OR \
                        outcome IN ('needs_staff','unmatched','ambiguous_number','no_open_reminder','unknown','rejected')) \
                 ORDER BY received_at, id LIMIT $1 OFFSET $2",
                [rows.fetch()?.into(), rows.offset()?.into()],
            ))
.await?;
        rows.iter()
            .map(|r| {
                Ok(StaffItem {
                    id: r.col("id")?,
                    received_at: r.col("received_at")?,
                    outcome: r.col::<String>("outcome")?.parse()?,
                    intent: r.col("intent")?,
                    person_id: r.col("person_id")?,
                    appointment_id: r.col("appointment_id")?,
                    body: r.col("body")?,
                    body_complete: r.col("body_complete")?,
                })
            })
            .collect()
    }

    /// A named person dealt with it: it leaves the list. Audited. Returns false when there was nothing to mark.
    pub async fn mark_handled(&self, id: Uuid, who: &str, ctx: &UserContext) -> Result<bool> {
        let who = crate::validation::named_person(
            who,
            "marking a text as handled needs a signed-in person",
        )?;
        let txn = self.db.begin_txn().await?;
        let marked = txn
            .run(Stmt::new(
                "UPDATE inbound_texts SET handled_at = now() WHERE id = $1 AND handled_at IS NULL",
                [id.into()],
            ))
            .await?;
        if marked.rows_affected() == 0 {
            return Ok(false);
        }
        AuditLogRepository::log(
            &txn,
            "inbound_text",
            id,
            "handled",
            None,
            Some(serde_json::json!({ "handled_by": who })),
            ctx,
        )
        .await?;
        txn.commit().await.map_err(Error::Database)?;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::{Intent, prepare_body};

    #[test]
    fn a_longer_copy_does_not_extend_the_limit_for_automatic_actions() {
        let command = format!("YES{}", "!".repeat(997));
        assert_eq!(prepare_body(&command).2, Intent::Confirm);
        let longer = format!("{command}!");
        assert_eq!(prepare_body(&longer), (longer, true, Intent::Unknown));
        let survey = format!("STOP SURVEYS{}", "!".repeat(4096));
        let (saved, complete, intent) = prepare_body(&survey);
        assert_eq!(saved.chars().count(), 4096);
        assert!(!complete);
        assert_eq!(intent, Intent::StopSurveys);
        assert_eq!(prepare_body(&format!("{survey} later")).2, Intent::Unknown);
    }
}
