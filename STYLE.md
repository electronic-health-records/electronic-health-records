# Style

How code and documents are written here, by language, and what holds each rule. A rule held by a gate fails the build;
a rule marked **by review** is kept only by people reading the change. House rules for words (spelling, durations,
strings on screen) and the review checklist are in [contributing](CONTRIBUTING.md); why the main rules exist is in the
[decision records](spec/adrs/index.md) and [Rust patterns for clinical software](docs/learning/rust-healthcare.md).

Run `sh scripts/ci-local.sh --fast` before a push: it runs every gate below that needs no database.

## Rust (service, domain crate, matcher)

| Rule | Held by |
| --- | --- |
| `rustfmt` defaults; no `rustfmt.toml` | `scripts/gates/service-fmt.sh`, `matcher-fmt.sh`, the pre-commit hook |
| No `unwrap`, `expect`, `panic!`, unchecked indexing, `unreachable!`, `todo!` outside tests; use `?`, `let … else`, `.get()` | `[workspace.lints.clippy]` in the service's `Cargo.toml`; `service-clippy.sh` |
| No unchecked arithmetic and no `as` casts in library and binary code: `checked_*`, `try_from` | `service-clippy-arithmetic.sh`, `matcher-clippy-arithmetic.sh` (plain `cargo clippy` does not run these) |
| An `#[allow]` is `#[expect(…, reason = "…")]` with a reason | the arithmetic gates (`allow_attributes`, `allow_attributes_without_reason`) |
| Every public item has a doc comment; documentation builds with no warning, private items included | `#![deny(missing_docs)]` in each `lib.rs`; `service-doc.sh`, `matcher-doc.sh` |
| No `unsafe` in the service | `#![forbid(unsafe_code)]` in its `lib.rs` |
| A test is named as a sentence about behaviour (`a_late_update_does_not_undo_a_newer_one`), so a failure reads as the broken rule | by review |
| An error or log line names a field and a reason, never a patient's value | marker tests (`tests/mllp_feed.rs` and others) for the feed; elsewhere by review |
| Settings and pack files are parsed with `#[serde(deny_unknown_fields)]` | by review |
| SQL takes values as bound parameters; SQL built with `format!` is wrapped in `AssertSqlSafe` and counted | `tests/built_sql_census.rs` |
| A new dependency is past the waiting period and passes `cargo deny` | `deny.toml`, CI; [policy](docs/security/policy.md) |

## TypeScript and Svelte (clinician UI)

| Rule | Held by |
| --- | --- |
| Prettier formatting, with `prettier-plugin-svelte` | `pnpm run lint` (`ui-lint.sh`), the pre-commit hook |
| ESLint recommended, TypeScript and Svelte rule sets; an unused argument starts with `_` | `eslint.config.js`; `ui-lint.sh` |
| Types check strictly, indexed access included | `pnpm run check` and `check:tests` (`ui-check.sh`, `ui-check-tests.sh`) |
| Svelte 5 runes (`$state`, `$props`, `$derived`); no `export let` | by review (no component uses `export let` on 2026-12-13) |
| No inline `style=""`: computed styles use the `style:` directive, because the content security policy forbids inline style attributes | the policy in `vite.config.ts`: the browser refuses the style at run time; by review |
| Words on screen come from the locale tables, never a literal in a page; a translation is never called reviewed unless a speaker reviewed it | `tests/unit/i18n.test.ts` and [contributing](CONTRIBUTING.md) |
| A link goes through `localizePath` | `tests/unit/links-use-localize-path.test.ts` |
| Environment variables are declared in `src/env.ts` with `defineEnvVars` and read from `$app/env/private` | by review; `AGENTS.md` |
| Widgets come from the Lily Design System | by review |
| The browser holds no token; only the server-side proxy talks to the API | `tests/unit/proxy-handler.test.ts` and others; [ADR 0009](spec/adrs/0009-backend-for-frontend.md) |

## SQL migrations

| Rule | Held by |
| --- | --- |
| A migration is a `.sql` file in the service's `migrations/`, with no down file | `tests/migration_down.rs`; [persistence](spec/10-persistence.md) |
| No migration adds a way to delete or rewrite clinical data; record tables get the append-only triggers | `tests/audit_immutable.rs` and the store tests (need Postgres); by review |
| Ids are `uuid`, never compared as text | `tests/sql_census.rs` |
| After a migration that adds a table or view: `python3 scripts/generate-schema-map.py` | `docs-schema-map.sh` |

## Markdown and documents

| Rule | Held by |
| --- | --- |
| Every relative link resolves | `python3 scripts/check-links.py .` (`docs-links.sh`) |
| Generated pages are regenerated, never edited by hand: the status block, `llms.txt`, the schema map, the requirements trace, the measures | `docs-status.sh`, `docs-llms.sh`, `docs-schema-map.sh` and the rest; [AGENTS.md](AGENTS.md) says when to run each |
| Plain, short sentences; say what is not built or not verified | by review; every `CHANGELOG.md` entry has a "Not done / not verified" line |
| Lines wrap at about 120 characters | by review, and not always kept |
| Spelling with `-ize` endings; durations as calendar or business days | by review ([contributing](CONTRIBUTING.md)) |
| A tutorial's commands are run as written, and the page says when and where | `scripts/check-tutorials.py` (without a stack on every push; `--run` by hand) |

## Commits

One item per commit, its specification, code and test together, named files staged (never `git add -A`), and a
message that starts with a type and scope (`fix(feed):`, `docs(spec):`) and names the task id. Held by review and
by the pre-push hook running the fast gates.

## Not done, not verified

Written 2026-12-13 from the configuration files, the gate scripts, `AGENTS.md` and `CONTRIBUTING.md`. A rule marked
"by review" is not checked by any tool. The claim that no component uses `export let` was a search of `src/` on that
date. The Swift and Kotlin apps are not covered here; see their own `AGENTS.md`.
