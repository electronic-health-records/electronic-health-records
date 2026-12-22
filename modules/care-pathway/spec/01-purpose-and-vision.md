## 1. Purpose and Vision

### 1.1 Purpose

The **care-pathway entity** is the clinical care-pathway registry of
the Main X Index (the federated identity index of the repository this was
copied from, and not part of this one), which served a worldwide
public governmental system with millions of users. A *care pathway*
(also "clinical pathway", "critical pathway", "integrated care
pathway") is a structured, evidence-based, multidisciplinary plan of
care for a specific clinical condition or patient group over a
defined episode. It is delivered as a trio of subprojects that
compose into one capability:

| Subproject | Role |
|---|---|
| [care-pathway-service-with-rust](../care-pathway-service-with-rust/) | Registry service — axa CRUD + matching over REST; PostgreSQL persistence |
| [care-pathway-matcher-with-rust](../care-pathway-matcher-with-rust/) | Canonical pairwise matching library — deterministic + probabilistic, embedded by the service |
| [care-pathway-ui-with-svelte](../care-pathway-ui-with-svelte/) | Operator UI — SvelteKit SPA over the service's REST API |

The entity gives national health systems one canonical record per
published care pathway — NICE-style national guidelines, hospital and
trust pathways, integrated care pathways — regardless of how many
ministries, trusts, and guideline bodies hold a variant of that
pathway, deduplicated and matchable on the attributes that identify a
pathway (name, target condition codes, provider-scoped code, care
setting, document identifiers).

### 1.2 Vision

One canonical record per published care pathway, across national
health systems:

- **Registry of pathway identities.** The entity records *which*
  pathways exist and how they are identified — not the pathway
  content itself. Identifiers (DOI, Wikidata, guideline-registry ids,
  URIs) make it the linkage hub between guideline publishers,
  hospital pathway teams, and execution systems.
- **Explainable matching.** Every match decision returns a
  per-component score breakdown (name, condition codes, pathway
  code, care setting, interventions, keywords) that a clinical
  informatician or auditor can inspect — no black boxes.
- **Condition-code-centric.** Target condition codes (ICD-10 /
  ICD-11 / SNOMED CT) are the defining attribute of a pathway and
  carry the second-highest matching weight.
- **Multinational by design.** `in_language` on every record;
  operator surfaces localize to the locales in
  `agents/share/locales.md (not here)`
  (roadmap, §15).
- **Audit-grade.** Soft delete from day one; full audit logging and
  event streaming reach the family baseline on the roadmap (§15),
  suitable for NHS / HIPAA-grade information governance.

### 1.3 Non-goals

- **Not** a pathway *execution* engine — no BPMN / CMMN / DMN
  runtime, no CQL evaluation, no CDS Hooks integration. Execution
  belongs to EHR and decision-support platforms; this registry
  interoperates with them via identifiers (§17).
- **Not** a patient record system — it holds pathway *definitions*,
  never patient-level data. In the original family, person identity
  was the person entity (not in this repository).
- **Not** a FHIR `PlanDefinition` authoring or content store —
  pathway content (step timings, variance tracking, outcomes) stays
  in the publishing system; import/export of `PlanDefinition`
  identifiers is roadmap (§15).
- **Not** an authentication / authorisation provider. In the original family, sign-on was the
  authentication entity (not in this repository; passwordless
  magic-link, cookie session + PASETO v4 public cross-service tokens —
  see `agents/share/authentication-sessions.md (not here)`,
  which supersedes the prior RS256-JWT + JWKS model); this entity is a
  token *verifier* (roadmap, §15).
