//! Part of [`super`]: billing.

use super::*;
use crate::db::sql::Transact;

#[utoipa::path(
    post,
    path = "/api/hl7/v2/dft",
    tag = "Hl7",
    summary = "Dft",
    description = "Post a DFT^P03 message. Blank FT1-4 uses the posting time. An unreadable FT1-4 returns AE before resolving the patient or posting any charges.",
    responses(
        (status = 200, description = "The HL7 v2 ACK frame (`text/plain`); an `AE` or `AR` acknowledgement gives the reason in `MSA-3` (there is no `ERR` segment)", body = String, content_type = "text/plain"),
        (status = "4XX", description = "Client error; an RFC 9457 problem (`application/problem+json`) with a machine-readable `code`"),
        (status = "5XX", description = "Server or upstream error; an RFC 9457 problem (`application/problem+json`)"),
    )
)]
pub async fn dft(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: String,
) -> impl IntoResponse {
    let (msg, h) = match parse_with_header(&body) {
        Ok(parsed) => parsed,
        Err(ack) => return ack,
    };
    let (parsed, currency) = match parse_charges(&msg, &h.inbound) {
        Ok(p) => p,
        Err(ack) => return ack,
    };
    let r = match resolve_parsed_person(&state, &headers, msg, h).await {
        Ok(r) => r,
        Err(ack) => return ack,
    };
    let person_id = r.person_id;
    let audit = r.audit;
    let count = parsed.len();
    let outcome = state
        .db
        .in_txn::<_, (uuid::Uuid, usize)>(|txn| {
            Box::pin(async move {
                use crate::db::repositories::billing::BillingRepository;
                let account = match BillingRepository::lock_open_account(txn, person_id).await? {
                    Some(a) => a,
                    None => {
                        let acct = Account::new(person_id, currency.clone());
                        let saved = BillingRepository::create_account(txn, &acct).await?;
                        AuditLogRepository::log(
                            txn,
                            "account",
                            saved.id,
                            "open_via_hl7v2_p03",
                            None,
                            Some(patient_administration_system_domain::jsonx::snapshot(
                                &saved,
                            )),
                            &audit,
                        )
                        .await?;
                        saved
                    }
                };
                let account_id = account.id;
                for ft1 in &parsed {
                    let money = Money::parse(&ft1.amount, currency.clone()).map_err(|_| {
                        crate::Error::validation(format!(
                            "FT1[{}]-11.1 amount is not a number, or has over {} decimal places",
                            ft1.label(),
                            currency.minor_units()
                        ))
                    })?;
                    let mut charge =
                        Charge::new(account_id, ft1.code.clone(), ft1.description.clone(), money);
                    if let Some(at) = ft1.posted_at {
                        charge.posted_at = at;
                    }
                    crate::validation::validate_charge(&charge)?;
                    crate::validation::check_account_takes(&account, &charge)?;
                    let saved = BillingRepository::create_charge(txn, &charge).await?;
                    AuditLogRepository::log(
                        txn,
                        "charge",
                        saved.id,
                        "post_via_hl7v2_p03",
                        None,
                        Some(patient_administration_system_domain::jsonx::snapshot(
                            &saved,
                        )),
                        &audit,
                    )
                    .await?;
                    OutboxRepository::publish(
                        txn,
                        "ChargePosted",
                        &serde_json::json!({
                            "charge_id": saved.id,
                            "account_id": account_id,
                            "person_id": person_id,
                            "source": "hl7v2_p03",
                        }),
                    )
                    .await?;
                }
                Ok((account_id, count))
            })
        })
        .await;
    match outcome {
        Ok((account_id, n)) => {
            let diag = if n == 1 {
                format!("charge posted account={account_id}")
            } else {
                format!("charges_posted={n} account={account_id}")
            };
            aa(&r.inbound, Some(&diag))
        }
        Err(e) => ae(&r.inbound, &e.client_message()),
    }
}

/// The FT1 charges of a DFT^P03 message, all in one currency, or the ACK to send back when they are not.
fn parse_charges(
    msg: &crate::hl7v2::Message,
    inbound: &Inbound,
) -> std::result::Result<(Vec<crate::hl7v2::pid_translation::Ft1>, Iso4217), Hl7Response> {
    let ft1_segs: Vec<_> = msg.segments_named("FT1").collect();
    if ft1_segs.is_empty() {
        return Err(ae(inbound, "no FT1 segments"));
    }
    let mut parsed: Vec<crate::hl7v2::pid_translation::Ft1> = Vec::with_capacity(ft1_segs.len());
    let mut shared_currency: Option<String> = None;
    for seg in &ft1_segs {
        let ft1 = match parse_ft1(seg) {
            Ok(f) => f,
            Err(e) => return Err(ae(inbound, &client_text(&e))),
        };
        if !matches!(ft1.transaction_type.as_str(), "CG" | "") {
            return Err(ae(
                inbound,
                &format!(
                    "FT1[{}]-6 transaction type not supported (CG only)",
                    ft1.label()
                ),
            ));
        }
        match &shared_currency {
            None => shared_currency = Some(ft1.currency.clone()),
            Some(c) if c == &ft1.currency => {}
            Some(_) => {
                return Err(ae(
                    inbound,
                    &format!(
                        "FT1[{}]-11.2 currency differs from an earlier FT1",
                        ft1.label()
                    ),
                ));
            }
        }
        parsed.push(ft1);
    }
    let Some(currency_code) = shared_currency else {
        return Err(ae(inbound, "no FT1 segments"));
    };
    let currency = match Iso4217::new(&currency_code) {
        Ok(c) => c,
        Err(e) => return Err(ae(inbound, &client_text(&e))),
    };

    Ok((parsed, currency))
}
