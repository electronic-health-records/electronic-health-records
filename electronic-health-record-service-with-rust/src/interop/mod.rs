//! Interoperability: mapping between the service's records and the formats other systems speak.
//! The FHIR `Patient`, `AllergyIntolerance` and `AuditEvent` mappings are served by `controllers/fhir.rs`; the HL7 v2
//! one is used by the MLLP feed (`crate::adt_feed`), and the SNOMED check by the allergy and entry stores.
//!
//! - [`fhir_flag`]: a reasonable adjustment as a FHIR R4 `Flag` (out only).
//! - [`fhir_allergy`]: an allergy as a FHIR R4 `AllergyIntolerance` (out only).
//! - [`fhir_condition`]: a problem as a FHIR R4 `Condition` (out only, EH-15).
//! - [`fhir_observation`]: a vital sign as a FHIR R4 `Observation` (out only).
//! - [`fhir_audit`]: an audit row as a FHIR R4 `AuditEvent`, claiming a BALP profile only when it meets it.
//! - [`fhir_patient`]: FHIR R4 `Patient` (crate `fhir`).
//! - [`hl7_adt`]: HL7 v2 ADT patient feeds and their acknowledgements (crates `er7`, `hl7`).
//! - [`hl7_charset`]: the character set an HL7 v2 message says it is in (crate `encoding_rs`).
//! - [`redact`]: an HL7 v2 message with its values masked, for a log line (IH-4).
//! - [`terminology`]: SNOMED CT identifier checks (crate `snomed`).
//!
//! A mapping that cannot carry something says so (`dropped`, `warnings`) instead of discarding it
//! silently: this is a patient record.

pub mod fhir_allergy;
pub mod fhir_audit;
pub mod fhir_condition;
pub mod fhir_device;
pub mod fhir_flag;
pub mod fhir_immunization;
pub mod fhir_observation;
pub mod fhir_patient;
pub mod hl7_adt;
pub mod hl7_charset;
pub mod redact;
pub mod terminology;
