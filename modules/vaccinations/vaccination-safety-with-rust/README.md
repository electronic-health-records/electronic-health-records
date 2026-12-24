# vaccination-safety

A vaccination goes wrong when a gap in what is known is read as an answer: a dose nobody recorded, a question nobody asked, a vial whose cold chain nobody wrote down, a batch left blank. This module starts with the rules that need no database, and each says "unknown" when it does not know.

**NOT FOR CLINICAL USE. No clinician has reviewed any rule or figure here.** A figure may be copied wrongly, or be out of date: nothing looks for a newer edition. What is not known is an answer of its own, and never reads as safe, due, done or normal.

What it holds, copied from documents that `content` names, each with the day it was read: the United Kingdom's routine childhood schedule for children born from 1 January 2025, ten questions before a dose, and the storage range.

Contains public sector information licensed under the [Open Government Licence v3.0](https://www.nationalarchives.gov.uk/doc/open-government-licence/version/3/), from the UK Health Security Agency, which has not seen or endorsed this crate.

See the module's [README](https://github.com/electronic-health-records/electronic-health-records/blob/main/modules/vaccinations/README.md), [specification](https://github.com/electronic-health-records/electronic-health-records/blob/main/modules/vaccinations/spec/index.md) and [hazard log](https://github.com/electronic-health-records/electronic-health-records/blob/main/modules/vaccinations/governance/clinical-safety/hazard-log.csv).

```sh
cargo test
```
