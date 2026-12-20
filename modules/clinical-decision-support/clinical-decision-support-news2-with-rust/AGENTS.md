# AGENTS.md — NEWS2

Read [`spec/index.md`](spec/index.md) first.

- **Pure and alone**: no IO, clock, randomness or panic, and no dependency but serde. It knows nothing of the engine, which uses it.
- **Never from memory**: a band comes from the Royal College of Physicians' charts, and both its edges are tested.
- **Missing is not zero**: no total without every parameter. Never round or convert a value, or choose a saturation scale.
- `Observations` and `News2` are also the service's API types; a change reaches `src/lib/news2.ts` in the UI.
- Not built: property tests, mutation testing.
