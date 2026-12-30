//! Voice reminders with keypad options (CAP-13).
//!
//! An outbound reminder call carries the same single-use token as a text or email link, and the telephony
//! carrier asks us what to say and what to do with each key press. The PAS does not place the call or run the
//! voice: it answers two questions, "what do I say" (`menu`) and "they pressed this" (`press`), over the same
//! safe machinery as the reply link, so everything the link guarantees holds here too.
//!
//! - **One choice per key**, in the patient's language (English or Welsh), the same options in both:
//!   1 confirm, 2 a different time, 3 cancel, 9 hear it again.
//! - **Cancel asks twice** (a voice call is easy to fumble): 3 then 1 to cancel, 2 to keep.
//! - **A different time offers real slots** (CAP-5): 1, 2, 3 choose one, 0 goes back; with none to offer a
//!   person phones.
//! - **Safe, because it is the link**: the token is single use, a held cancel on an urgent pathway is held, and
//!   an expired or used token says so and ends the call.
//! - The carrier echoes the complete state. A time menu identifies the offer and ordered times.
//!   A carrier that identifies a press can retrieve its final answer until the link expires.
//!
//! Not here: placing the call, text to speech, and the carrier contract (NOT-3).

use std::sync::Arc;

use serde::Serialize;

use crate::db::repositories::audit::UserContext;
use crate::inbound::messages::{self, Kind, Lang};
use crate::reply_links::{LinkAction, ReplyLinks};
use crate::{Error, Result};

#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
pub struct IvrReply {
    /// What the call says next, in the patient's language.
    pub say: String,
    /// The keys that mean something now. Empty when the call is over.
    #[schema(value_type = Vec<String>)]
    pub accepts: Vec<char>,
    /// Send this back with the next key press.
    pub state: String,
    /// True when the call has done what it was for and should end.
    pub done: bool,
}

pub struct IvrService {
    links: Arc<ReplyLinks>,
}

impl IvrService {
    pub fn new(links: Arc<ReplyLinks>) -> Self {
        Self { links }
    }

    async fn lang_and_when(&self, token: &str) -> Result<(Lang, String, bool)> {
        let info = self.links.info(token).await?;
        let lang = Lang::from_preference(Some(info.language));
        Ok((lang, info.when, info.state == "open"))
    }

    /// The link is used, expired or invalid: say so and end the call. Nothing is changed.
    fn over(&self, lang: Lang) -> IvrReply {
        Self::finish(messages::text(lang, Kind::Failed, "", None))
    }

    /// What to say when the call connects.
    pub async fn menu(&self, token: &str) -> Result<IvrReply> {
        let (lang, when, open) = self.lang_and_when(token).await?;
        if !open {
            return Ok(self.over(lang));
        }
        Ok(IvrReply {
            say: messages::ivr_menu(lang, &when),
            accepts: vec!['1', '2', '3', '9'],
            state: "menu".into(),
            done: false,
        })
    }

    fn finish(say: String) -> IvrReply {
        IvrReply {
            say,
            accepts: vec![],
            state: "done".into(),
            done: true,
        }
    }

    /// The patient pressed `digit` in `state`.
    pub async fn press(
        &self,
        token: &str,
        state: &str,
        digit: char,
        ctx: &UserContext,
    ) -> Result<IvrReply> {
        self.press_once(token, state, digit, None, ctx).await
    }

    /// AD-102. Only an exact redelivery can hear the answer to a completed press.
    pub async fn press_with_id(
        &self,
        token: &str,
        state: &str,
        digit: char,
        press_id: Option<uuid::Uuid>,
        carrier: &UserContext,
    ) -> Result<IvrReply> {
        if press_id.is_some_and(|id| id.is_nil()) {
            return Err(Error::validation("press_id must be a non-nil UUID"));
        }
        // The carrier scope is empty or fixed-width hex. The variable-length state comes last.
        let key = press_id.map(|id| {
            let scope = crate::writeback::carrier_key(carrier, None);
            crate::link_token::hash(&format!("{scope}/{id}/{digit}/{state}"))
        });
        // The audit actor remains the link, since no patient signed in.
        let ctx = UserContext {
            user_id: Some(format!("ivr:{}", crate::link_token::audit_tag(token))),
            user_ip: carrier.user_ip.clone(),
            user_agent: carrier.user_agent.clone(),
        };
        let result = self
            .press_once(token, state, digit, key.as_deref(), &ctx)
            .await;
        // Both deliveries may have read an open link before one won the claim.
        if matches!(result, Err(Error::Conflict(_)))
            && let Some(key) = key
            && let Some(answer) = self.links.voice_answer(token, &key).await?
        {
            return Ok(Self::finish(answer));
        }
        result
    }

    async fn press_once(
        &self,
        token: &str,
        state: &str,
        digit: char,
        key: Option<&str>,
        ctx: &UserContext,
    ) -> Result<IvrReply> {
        let (lang, when, open) = self.lang_and_when(token).await?;
        if !open {
            if let Some(key) = key
                && let Some(answer) = self.links.voice_answer(token, key).await?
            {
                return Ok(Self::finish(answer));
            }
            return Ok(self.over(lang));
        }
        let menu = || IvrReply {
            say: messages::ivr_menu(lang, &when),
            accepts: vec!['1', '2', '3', '9'],
            state: "menu".into(),
            done: false,
        };
        match (state, digit) {
            ("menu", '1') => {
                let o = self
                    .links
                    .act_inner(token, LinkAction::Confirm, false, None, key, ctx)
                    .await?;
                Ok(Self::finish(o.message))
            }
            ("menu", '2') => self.times(token, lang, None, key, ctx).await,
            ("menu", '3') => Ok(IvrReply {
                say: messages::ivr_cancel_sure(lang),
                accepts: vec!['1', '2'],
                state: "cancel_sure".into(),
                done: false,
            }),
            ("menu", '9') => Ok(menu()),
            (menu_state, d) if menu_state == "times" || menu_state.starts_with("times:") => {
                if d == '0' {
                    Ok(menu())
                } else {
                    self.times(token, lang, Some((menu_state, d)), key, ctx)
                        .await
                }
            }
            ("cancel_sure", '1') => {
                let o = self
                    .links
                    .act_inner(token, LinkAction::Cancel, true, None, key, ctx)
                    .await?;
                Ok(Self::finish(o.message))
            }
            ("cancel_sure", '2') => {
                let mut m = menu();
                m.say = format!("{} {}", messages::ivr_kept(lang), m.say);
                Ok(m)
            }
            ("cancel_sure", _) => Ok(IvrReply {
                say: format!(
                    "{} {}",
                    messages::ivr_retry(lang),
                    messages::ivr_cancel_sure(lang)
                ),
                accepts: vec!['1', '2'],
                state: "cancel_sure".into(),
                done: false,
            }),
            ("menu", _) => {
                let mut m = menu();
                m.say = format!("{} {}", messages::ivr_retry(lang), m.say);
                Ok(m)
            }
            _ => Err(Error::validation(
                "state must be menu, times or cancel_sure",
            )),
        }
    }

    /// Read the current menu. Only a choice made against that exact menu can move the booking.
    async fn times(
        &self,
        token: &str,
        lang: Lang,
        mut choice: Option<(&str, char)>,
        press: Option<&str>,
        ctx: &UserContext,
    ) -> Result<IvrReply> {
        let selecting = choice.is_some();
        loop {
            let o = self
                .links
                .act_inner(token, LinkAction::Reschedule, false, None, press, ctx)
                .await?;
            if o.options.is_empty() {
                // No alternatives remain. The link has handed the request to staff.
                return Ok(Self::finish(o.message));
            }
            let offer = o
                .offer_id
                .ok_or_else(|| Error::internal("times without an offer"))?;
            let mut key = offer.to_string();
            for option in &o.options {
                key.push_str(&format!("/{}/{}", option.slot_id, option.starts_at));
            }
            let state = format!("times:{}", crate::link_token::hash(&key));
            let mut accepts: Vec<char> = ('1'..='9').take(o.options.len()).collect();
            if let Some((previous, digit)) = choice
                && previous == state
                && let Some((_, slot)) = accepts.iter().zip(&o.options).find(|(d, _)| **d == digit)
            {
                match self
                    .links
                    .choose_from(
                        token,
                        slot.slot_id,
                        Some((offer, slot.starts_at)),
                        press,
                        ctx,
                    )
                    .await
                {
                    Ok(done) => return Ok(Self::finish(done.message)),
                    Err(Error::Conflict(_) | Error::Validation(_)) => {
                        // Lost the slot between reading and booking. Refresh once without applying the key.
                        choice = None;
                        continue;
                    }
                    Err(e) => return Err(e),
                }
            }
            let whens: Vec<_> = o.options.into_iter().map(|opt| opt.when).collect();
            let mut say = messages::ivr_times(lang, &whens);
            if selecting {
                let prefix = if choice.is_some_and(|(previous, _)| previous == state) {
                    messages::ivr_retry(lang)
                } else {
                    messages::ivr_kept(lang)
                };
                say = format!("{prefix} {say}");
            }
            accepts.push('0');
            return Ok(IvrReply {
                say,
                accepts,
                state,
                done: false,
            });
        }
    }
}
