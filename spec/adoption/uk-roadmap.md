# The United Kingdom: from here to a first site (UR, draft)

**NOT FOR CLINICAL USE. Not legal or regulatory advice, and no claim of compliance.** Written by an AI coding assistant on
2026-12-25 from the sources at the end. No Clinical Safety Officer, data protection officer, regulatory adviser or assessor has
read it. It covers England's rules first, because those are the sources that were read: Wales, Scotland and Northern Ireland
have their own bodies and were not looked at here ([Wales](../wales/index.md)).

**In one paragraph.** The software cannot meet these standards by itself: most of what they ask for is a named person's or an
organisation's to do. Nobody has yet taken the part of the manufacturer, and everything else waits on that. Until then the
useful work is to have the material ready for whoever does. Of the 61 requirements of DCB0129, this repository holds 4, has
part of 25, and has nothing for 32 ([line by line](../../governance/clinical-safety/dcb0129-gap.md)).

## What applies, and to whom

| Rule | Whose it is | State on 2026-12-25 |
|---|---|---|
| **DCB0129**: clinical risk management in making a health IT system | The manufacturer, with its own Clinical Safety Officer | Version 4.2 of 2018 is current. A review of it and of DCB0160 closed to comments in 2026; no result was found |
| **DCB0160**: the same in deploying and using one | Each site, with **its** own Clinical Safety Officer | Version 3.2 of 2018 is current; the same review |
| **UK GDPR**, Data Protection Act 2018 | The site, as controller; whoever hosts or supports it, as processor | A [DPIA draft](../../governance/dpia.md) for the site to complete |
| **DSPT**: the Data Security and Protection Toolkit | Every organisation with access to NHS patient data and systems. Suppliers are its category 2 | Version 9 (2026-27) was published on 2 October 2026; the deadline is 30 June 2027 |
| **DTAC**: the assessment a buyer uses | The manufacturer, for the buyer | Form 2.0; [draft answers](dtac-answers.md) |
| **UK Medical Devices Regulations 2002** | The manufacturer, feature by feature, if any feature is a device | No feature has been judged (OQ-6) |

**Two officers, not one.** DCB0129 asks the manufacturer's top management to nominate a Clinical Safety Officer; DCB0160 asks each
health organisation to nominate one too, and to buy only what complies with DCB0129. This project's decision that "each site
names its own" (OQ-2) answers DCB0160. It leaves DCB0129 unanswered: a site cannot be handed a manufacturer's safety case that
nobody made. In both, the officer must be a clinician with a current professional registration who knows risk management.

**The duty may become stricter.** NHS England says that bodies must today "have regard to" these two standards, that the law
behind them now says "must comply" (since 7 July 2025) and can reach IT providers (since 5 February 2026), and that a new version
is likely to use both powers.

## The order

Each stage ends at a hold point: a person signs, or the next does not begin. No dates are given, because each length depends on
people who have not been found. Stages 4 to 6 can run side by side.

| Stage | What is done | Who decides | It is finished when |
|---|---|---|---|
| **0. Who makes it** | Choose the manufacturer: the person or organisation that answers for the design (OQ-UR1) | The maintainer | A named legal person has said so in writing |
| **1. What it is for** | One statement of intended use and clinical scope (UR-1). Then each feature is set against the medical device rules, with that statement in hand (UR-5) | The manufacturer, with regulatory advice | The statement is signed, and each feature is *device*, *not a device*, or *left out* |
| **2. Who answers for safety** | A Clinical Safety Officer is appointed. The [plan](../../governance/clinical-safety/risk-management-plan.md) gets criteria for an acceptable risk (UR-2), phases, and who may release | Top management appoints; the officer approves | The plan is approved. `reviewers.txt` and `reviewer-keys` name the officer, so that a hazard can be accepted for the first time |
| **3. The hazards** | A group of several disciplines goes through the [log](../../governance/clinical-safety/hazard-log.csv): what is missing, each rating, each control, highest scores first | The officer | Every hazard is accepted, or has a control to build. The questions that wait for an officer are answered |
| **4. The evidence** | Controls that name no test get one. Third-party parts are judged for clinical risk (UR-4). Real users try it with made-up patients (AS-4) | The officer | Each control is verified, and shown to work in use |
| **5. When something goes wrong** | A way to report a safety concern, a log of incidents, and somebody who answers (UR-3) | The manufacturer | An exercise has gone from a report to an answer |
| **6. Data and security** | DPIA, record of processing and retention with a data protection officer. An outside penetration test. The DSPT, and Cyber Essentials if buyers ask | The manufacturer for its own; the site for its own | The DSPT is published, and the test's findings are dealt with |
| **7. The safety case** | The [report](../../governance/clinical-safety/safety-case-report-template.md), with the log, for one release. Then the DTAC form | The officer approves; top management signs | A buyer can be given both |
| **8. One site** | The site's own DCB0160 work, below. One place, a few functions, in [stages](../15-roadmap.md) | The site's officer; its top management accepts what risk remains | The [roll-out record](../../governance/clinical-safety/roll-out-record-template.md) of the first stage is signed |

## Stage 0 is the decision that everything waits for

DCB0129's "Manufacturer" is whoever is responsible for the design, manufacture, packaging or labelling of a system, or who adapts
one before it is put into service. Two answers are open:

- **A. Stay source code.** The project publishes software and says that it is not for clinical use. An organisation that takes
  it, adapts it and puts it into service becomes the manufacturer, and does stages 1 to 7 itself. This is what the
  [DTAC answers](dtac-answers.md) assume today.
- **B. Become the manufacturer.** A legal body stands behind the software, appoints an officer, publishes a safety case, reports
  incidents, and answers when a hospital calls.

**Recommended: A for now, and prepared for B.** B needs a clinician, an organisation and support that do not exist, and a safety
case with nobody behind it is worse than none. A has a cost to say aloud: no NHS body could buy this as it stands. OQ-UR1 asks.

## Is any of it a medical device?

The MHRA's guidance says that an electronic patient record that simply replaces a patient's paper file is not a device. It also
says that decision support is usually one when it applies automated reasoning, "such as a simple calculation, an algorithm", and
that calculators drawing on fields in an electronic patient record are likely to be devices where the calculation or its data
cannot be easily verified. So the record is one question, and these features are each another. **None has been judged:**

| Feature | Why it has to be asked | Today |
|---|---|---|
| Average of blood pressures ([OM-10](../../electronic-health-record-service-with-rust/spec/index.md)) | It calculates from the record's fields | Off unless a site turns it on (`EHR_CALCULATORS`) |
| Vital signs marked high or low | It compares a value with a range, which the sender gives | On |
| Vaccinations due | It compares a person's age and history with a published schedule | On |
| Malnutrition criteria | It applies published criteria to what was entered | On |
| Fluid balance | It adds and subtracts, and says what is missing | On (API and UI screen) |
| Duplicate check at registration | It scores two people's details. Administrative, and a wrong merge can harm | On |
| Early warning and organ failure scores, decision support, and the modules' rules | They calculate scores or apply rules to a patient's data | Separate modules, which the record does not use |

The manufacturer decides each, for its own statement of intended use. Until then a site should take every "On" above as undecided. A [feature-by-feature worksheet](../../governance/clinical-safety/medical-device-assessment.md) (UR-5, draft) sets out the MHRA qualification questions and repository facts for each row, with the manufacturer's verdict left blank.

## Data security: what a supplier is asked, and what the software can show

DSPT category 2 is mostly about an organisation: its staff, contracts, training, board and audits. These lines are about software:

| Item (version 9) | Asks | The software today |
|---|---|---|
| 4.5.6 | Software for health and care supports identity federation or multi-factor sign-in, or there is an approved, resourced plan to do so by 30 June 2027 | Sign-in is by OpenID Connect, so a site's own identity service can be used through Keycloak. The [example deployment](../../operations/example-deployment/README.md) requires a second factor and tests it. NHS Care Identity Service and Entra ID have **not** been tried. The API can refuse a sign-in whose token does not say that a second factor was used (`EHR_SECOND_FACTOR`, off by default; UR-6, 2026-12-26) |
| 4.2.3, 4.4.1 | Logs are kept, protected from tampering and can be searched | A hash-chained audit trail with a key. Reviewing it is the site's work |
| 4.5.2 | Password rules, and protection against guessing | The identity service's: the example sets a length and a lock-out |
| 7.3.4 to 7.3.6 | Backups are made, tested, kept offline and secured | The example makes one copy, encrypted for a key held elsewhere, and restores it. No schedule and no recovery to a point in time ([backup](../../operations/backup/README.md)) |
| 9.2.1 | A yearly penetration test | Never done |
| 9.3.1 | Web applications withstand the common attacks | An [ASVS reading](../../docs/security/asvs.md), scans in CI, and no outside test |
| 9.3.6 | Data is protected in transit; TLS, where used, is 1.2 or better | The example takes only TLS 1.3 from a browser and between services and their databases, and tests that. Between containers on its one machine there is plain HTTP |

## What a site does (DCB0160)

The site's version has the same shape: its own officer, plan, hazard log, safety case and incident log. These are extra, or differ:

| Requirement | Asks the site to | What this repository can give |
|---|---|---|
| 2.5.1 | Buy only what complies with DCB0129, and use the manufacturer's safety case report | **Nothing yet.** This stops a site before anything else does |
| 2.2.2 | Have top management authorise the deployment and accept what risk remains | The roll-out record |
| 4.2.3 | Define where the system is used, and by whom | The [per-site report](../../governance/production-readiness.md) and its list of functions |
| 7.1.1 | Assess its own customisations before deployment | The national packs in use, which the service writes to its log when it starts |
| 7.3.1 | Apply its process to every update | Changelogs that say what was not tested, and which hazards changed |
| 7.4.1 to 7.4.4 | Apply it to decommissioning too, with a report, and mind the data that moves to the next system | Export jobs, for parts of the record. No tool that moves a whole site's data out |

## What can be done here without waiting (UR)

These need nobody's appointment. Each ends as a draft for the officer or the manufacturer: UR-1 a statement of intended use (drafted 2026-12-27), UR-2
criteria for an acceptable risk (proposed 2026-12-27), UR-3 a route and a log for safety concerns (built 2026-12-27), UR-4 the third-party parts judged for clinical risk (tabled 2026-12-27, judged by nobody),
UR-5 the [feature-by-feature device worksheet](../../governance/clinical-safety/medical-device-assessment.md) (drafted 2026-12-30, verdicts blank), UR-6 the API refusing a sign-in without a second factor (built 2026-12-26). They are in
[tasks.md](../../tasks.md).

## Sources, read 2026-12-25

- DCB0129 Specification 4.2 and DCB0160 Specification 3.2, both 2 May 2018, in full:
  [DCB0129](https://digital.nhs.uk/isce/publication/isb0129), [DCB0160](https://digital.nhs.uk/isce/publication/SCCI0160).
- NHS England, [National review of clinical risk management standards: supporting information](https://www.england.nhs.uk/long-read/national-review-of-clinical-risk-management-standardsdcb0129-and-dcb0160-supporting-information/),
  29 June 2026, for the review and the change in the law; [the consultation](https://www.engage.england.nhs.uk/patient-safety/national-review-of-clinical-risk-management-standa/consultation/), closed.
- [DSPT 2026-27 version 9](https://www.dsptoolkit.nhs.uk/News/169), the category 2 (IT suppliers) items.
- MHRA, [Medical devices: software applications (apps)](https://www.gov.uk/government/publications/medical-devices-software-applications-apps), the
  stand-alone software guidance, searched for patient records, decision support and calculators and **not** read in full.

**Not read or not checked:** the two standards' implementation guidance; the medical device reforms proposed in 2026; UK GDPR itself; the
rules of Wales, Scotland and Northern Ireland; whether a buyer would ask for anything else. A later reader should look again at the
review's result before relying on any of this.
