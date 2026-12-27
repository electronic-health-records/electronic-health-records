# DCB0129, requirement by requirement (DRAFT)

**Not a claim of conformance, and NOT FOR CLINICAL USE.** Written by an AI coding assistant on 2026-12-25 from the standard's
own text and from this repository. No Clinical Safety Officer has read it. What to do about it, and in what order, is
[the UK roadmap](../../spec/adoption/uk-roadmap.md).

**Source.** *Clinical Risk Management: its Application in the Manufacture of Health IT Systems, Specification*, version 4.2,
2 May 2018 (DCB0129 Amd 24/2018), read from
[NHS England Digital](https://digital.nhs.uk/isce/publication/isb0129) on 2026-12-25. The words below are shortened: use the
standard's. It is under review, and its next version may differ ([the roadmap](../../spec/adoption/uk-roadmap.md) has the state of that).

**"The Manufacturer"** is the person or organisation responsible for the design, manufacture, packaging or labelling of a
health IT system, or for adapting one before it is put into service. Nobody has taken that part for this software (OQ-UR1), so
what is here is material for whoever does. The states:

- **held:** something here does what the words ask. Nobody qualified has agreed.
- **part:** some of it exists. The line says what is missing.
- **none:** nothing here does it.

| Requirement | Asks for | State | Here today |
|---|---|---|---|
| 2.1.1 | A documented clinical risk management process | part | The Method in [the plan](risk-management-plan.md): identify, rate, control, residual, review. It has no step that judges whether a risk is acceptable, and no monitoring after delivery |
| 2.2.1 | Top management gives resources and competent people, and nominates a Clinical Safety Officer | none | No organisation, and nobody nominated (OQ-2, OQ-UR1) |
| 2.2.2 | Levels of authorisation, in the plan | none | The plan says who may close a hazard, not who may release |
| 2.3.1 | The officer is a suitably qualified and experienced clinician | none | Nobody appointed |
| 2.3.2 | The officer holds a current professional registration | none | Nobody appointed |
| 2.3.3 | The officer knows risk management in clinical use | none | Nobody appointed |
| 2.3.4 | The officer makes sure that the process is followed | none | Nobody appointed. Scripts refuse some departures from it, such as closing a hazard with no named reviewer |
| 2.4.1 | People competent for the risk work given to them | none | The hazards and ratings were written by a developer and an AI assistant |
| 2.4.2 | Records of that competence | none | |
| 2.5.1 | Each third-party product in a release is assessed for clinical risk | part | [A table](third-party-parts.csv) says for each direct part what a patient would meet if it were wrong or away, and the hazards it bears on. Written by an AI assistant and judged by nobody; indirect dependencies, the phone apps and the separate modules are not in it |
| 2.5.2 | That assessment is in the safety case report | none | |
| 2.6.1 | The process is formally reviewed at planned intervals | none | No interval is set |
| 3.1.1 | A clinical risk management file, from the start | part | This directory, since 2026-10-21, with its history in git. The code is about as old; the plan came with the log, not before it |
| 3.1.2 | The file is kept for the life of the system | part | Kept so far |
| 3.1.3 | All formal documents and evidence are in the file | part | The log names tests and files across the repository. There is no index of the file itself |
| 3.1.4 | Decisions that influence the risk work are in the file | part | They are written down, in [open questions](../../spec/16-open-questions.md), `tasks.md` and the changelogs, and not gathered here |
| 3.2.1 | A plan, with the criteria for an acceptable risk | part | A plan, with [proposed criteria](risk-criteria.md) that no officer has approved (UR-2) |
| 3.2.2 | The officer approves the plan | none | Nobody appointed |
| 3.2.3 | The plan changes when the project or its key people do | part | It has been changed when found out of date, once by an audit |
| 3.2.4 | The plan is maintained | part | As above |
| 3.3.1 | A hazard log | held | [hazard-log.csv](hazard-log.csv): every change that touches what a clinician sees must change it, and CI checks its shape, its sums and that its evidence exists |
| 3.3.2 | The officer approves each version of the log | none | Nobody appointed. No hazard is accepted or closed |
| 3.3.3 | An issued log goes with each safety case report | none | No report |
| 3.4.1 | A clinical safety case | part | The evidence gathers, control by control. No argument is made from it that the system is safe for a stated use |
| 3.5.1 | A safety case report at each phase that the plan defines | none | [A template](safety-case-report-template.md). The plan defines no phases |
| 3.5.2 | The officer approves each report | none | |
| 3.5.3 | Each report is given to whoever receives the system | none | |
| 3.6.1 | A safety incident management log | held | [A log](safety-concerns.csv) with [a check](../../scripts/check-safety-log.py). Empty (UR-3) |
| 4.1.1 | The analysis that the plan describes is carried out | part | For every hazard in the log, by its author |
| 4.1.2 | *Should* be done by a group of several disciplines, the officer among them | none | One author |
| 4.1.3 | As thorough as the system's size and risk ask for | none | Nobody competent has judged that |
| 4.2.1 | The clinical scope | part | [A draft statement](intended-use.md) puts scope and use on one page; the [scope](../../spec/02-scope.md) and the plan's own list say more, and nobody has signed any of them |
| 4.2.2 | The intended use | part | [Drafted](intended-use.md) for a manufacturer to change. Nobody stands behind it, and which patients is not decided (OQ-UR2) |
| 4.3.1 | Known and foreseeable hazards, in normal use and in faults | part | The log has both. A list by its author is not known to be complete |
| 4.4.1 | Severity, likelihood and risk of each, by the plan's criteria | part | Every hazard has all three. [Proposed meanings](risk-criteria.md) for each step; the ratings were made before them and nobody has checked one |
| 5.1.1 | Each initial risk is judged acceptable or not, by the criteria | none | [Proposed criteria](risk-criteria.md) give each initial rating a level; nobody has judged any |
| 5.1.2 | One that is acceptable needs no further control | none | Follows from 5.1.1 |
| 6.1.1 | Controls for each unacceptable risk | part | Each hazard has controls. Which ones are needed waits for 5.1.1 |
| 6.1.2 | Each control is looked at for new hazards, and for what it does to old ones | part | Done for some, in the changelog's words. Not a step that leaves a record |
| 6.1.3 | New hazards from controls are managed the same way | part | They go in the log |
| 6.1.4 | The remaining risk is evaluated, by the criteria | none | The log says in words what remains, and gives it no rating, so the [proposed criteria](risk-criteria.md) cannot be applied to it |
| 6.1.5 | More controls where what remains is not acceptable | none | Follows from 6.1.4 |
| 6.1.6 | Where none is possible, benefits are weighed against the risk | none | |
| 6.2.1 | That weighing | none | |
| 6.2.2 | Where benefits do not outweigh the risk, it stays unacceptable, and the project *should* be looked at again | none | |
| 6.3.1 | The controls are built | part | Those in the log are, and what is not is said in `tasks.md` |
| 6.3.2 | Each control is verified | part | Many name a test. `scripts/check-hazard-log.py --report` lists the hazards that name none |
| 6.3.3 | Each control is shown to be effective | none | A test shows that a control works as written. Whether it lowers the risk to a patient, with real staff, nobody has looked |
| 6.4.1 | Every hazard's risk has been considered and accepted | none | None is accepted |
| 7.1.1 | A formal review before delivery | none | [The release checklist](../../operations/release/checklist.md) asks for the officer's decision, and there is no officer |
| 7.1.2 | Its result is in the safety case report | none | |
| 7.1.3 | The release's configuration is in the report | part | A release records its commit, its images and their contents (SBOM). There is no report to put them in |
| 7.2.1 | A process for collecting and reviewing safety concerns after deployment | part | A route and the steps for [safety concerns](safety-concerns.md). One maintainer reviews; nothing is deployed and no concern has gone through it |
| 7.2.2 | Each is weighed against the safety case | part | Each is weighed against the hazard log. There is no safety case |
| 7.2.3 | Action where one undermines it | part | The steps ask for a hazard change or a warning. Never yet used |
| 7.2.4 | Incidents are reported and resolved in good time | part | Proposed targets. One maintainer, nobody on call, nothing yet reported or resolved |
| 7.2.5 | A record of each incident and how it ended | held | [The log](safety-concerns.csv): what was done, who decided, when |
| 7.3.1 | The process is applied to every change | part | A change that is clinical must change the log in the same commit (task AS-1). Its author decides whether it is clinical |
| 7.3.2 | In proportion to the change | part | As above |
| 7.3.3 | A safety case report for a change that alters the risk | none | |
| 7.3.4 | An audit trail of all versions and patches released | held | Tags, signed commits, changelogs and image digests |

Not looked at: the standard's Implementation Guidance and its compliance assessment template, which an assessor would use.
