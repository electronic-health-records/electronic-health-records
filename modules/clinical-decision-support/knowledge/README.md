# Knowledge

Rules as data, one JSON file each, in the format of the [engine's specification](../clinical-decision-support-engine-with-rust/spec/index.md#4-rules-rule).

| File | What it is |
|---|---|
| [`example-analyte.json`](example-analyte.json) | An invented rule about an invented analyte. It has no clinical meaning |

NEWS2 (a crate of its own) and the allergy check (in the engine) are code, because they need more than comparisons. There is no real clinical
rule here: each one needs a source, a named clinical reviewer and a licence that allows it
([how](../agents/knowledge.md)).
