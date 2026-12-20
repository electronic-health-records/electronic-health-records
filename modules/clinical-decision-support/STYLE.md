# Style

| Rule | Held by |
| --- | --- |
| `rustfmt` defaults | `scripts/gates/rust-fmt.sh` |
| No panic, unchecked arithmetic, `as` cast or unchecked indexing in production code | the `deny` list in each crate root; `rust-clippy.sh` |
| No `unsafe`; every public item documented | `forbid(unsafe_code)`, `deny(missing_docs)`; `rust-doc.sh` |
| A test is named as a sentence about behaviour | by review |
| A rule, and the engine's own input, refuses unknown fields | `deny_unknown_fields`; tests |
| CDS Hooks and FHIR input ignores unknown fields, because those standards allow extensions | by review |
| Prettier, ESLint, strict TypeScript, Svelte 5 runes | `ui-static.sh` |
| No inline `style=""`: the content security policy forbids it | the browser; by review |
| Words on screen come from `src/lib/strings.ts` | by review |
| Every relative link resolves; generated text is current | `docs.sh` |
| Plain, short sentences; say what is not built | by review |
