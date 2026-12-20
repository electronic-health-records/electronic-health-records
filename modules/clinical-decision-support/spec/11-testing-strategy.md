## 11. Testing Strategy

1. **NEWS2 and engine**: both edges of every band; every missing input; every refusal.
2. **Service**: through the router, in memory. Every reason a reading is not used has a case.
3. **UI**: unit tests for what is sent; browser tests against the real service, in light and dark, with axe.
4. **Documents**: links, hazard log shape, generated status.

What each proves, and does not: [testing](../agents/testing.md). Not done: property tests and fuzzing (EN-2), mutation testing, load,
the CDS Hooks sandbox (CH-1), usability with clinicians (AS-3).
