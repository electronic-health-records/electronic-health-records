# Trusted Publishing: crates.io and npm (EH-29, assessment note)

**Assessment only — nothing is enabled, published, or changed in any workflow until the maintainer approves.**
Written 2026-12-30 for `EH-29`.

## Short answer

| Registry | Applies to this repository? | Can Trusted Publishing replace long-lived tokens today? |
|---|---|---|
| **crates.io** | **Yes** — 7 crates already exist on crates.io (`electronic-health-record-matcher`, `electronic-health-record-domain`, `electronic-health-record`, `care-pathway-matcher`, `revenue-cycle-management`, `vaccination-safety`, `nutrition-safety`). | **Yes, from GitHub Actions (or GitLab CI).** OIDC via `rust-lang/crates-io-auth-action@v1` exchanges a workflow OIDC JWT for a 30-minute publish token and revokes it at the end of the job. No long-lived `CARGO_REGISTRY_TOKEN` secret is stored. **Forge limit:** crates.io supports GitHub Actions and GitLab CI, not Codefloe; GitLab and Codefloe remain source mirrors while GitHub Actions runs `release.yml`. |
| **npm (npmjs.com)** | **Not today** — all six UI workspaces (`electronic-health-record-ui-with-svelte` and the five module UIs) are `"private": true` SvelteKit applications shipped as OCI container images rather than npm packages. | **Not needed today.** If a shared JS/TS package is ever published from this repository to npmjs.com, npm Trusted Publishing + `npm publish --provenance` via GitHub Actions OIDC (`id-token: write`) can replace static `NPM_TOKEN` after an initial manual publish. |

## crates.io Trusted Publishing: steps when the maintainer approves

Because all seven crates are already published on crates.io, no initial manual publish is required for them (any
brand-new eighth crate still needs one initial manual publish before crates.io allows configuring a Trusted Publisher).

1. **Create a protected GitHub Environment** (for example `crates-io`) in repository Settings → Environments:
   - Require maintainer review before deployment jobs start (human gate).
   - Restrict deployment branches/tags to `v*` tags (or release tags matching the release workflow).
2. **Register the Trusted Publisher on crates.io** for each of the seven crates (Crate Settings → Trusted Publishing → Add → GitHub Actions):
   - Repository owner: `electronic-health-records`
   - Repository name: `electronic-health-records`
   - Workflow filename: `release.yml` (or a dedicated `publish-crates.yml` if kept separate from OCI release builds)
   - Environment: `crates-io`
3. **Add a publish job** to the chosen workflow with minimal permissions (`permissions: { contents: read, id-token: write }`), bound to `environment: crates-io`, running only after `ci-ok` and tag checks succeed:
   - Exchange the OIDC JWT using `rust-lang/crates-io-auth-action@v1` (pinned by full commit SHA per repo policy).
   - Publish in dependency order:
     1. `electronic-health-record-matcher` (if its version is not yet on crates.io)
     2. `electronic-health-record-domain` (wait until the new matcher version is visible in the sparse index if updated together; pass `CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow` when publishing dependent workspace crates inside the 2-day publish-age cooldown)
     3. `electronic-health-record`
     4. Standalone crates (`care-pathway-matcher`, `revenue-cycle-management`, `vaccination-safety`, `nutrition-safety`) only when their manifest version is newer than crates.io.
4. **Harden crate settings after the first verified OIDC publish:**
   - Delete any stored `CARGO_REGISTRY_TOKEN` GitHub secret and revoke the old static crates.io token.
   - Optionally enable "Require Trusted Publishing" per crate on crates.io so static tokens can no longer publish new versions.

### Caveats specific to this repository

- **Ordered multi-crate publish:** `electronic-health-record-domain` and `electronic-health-record` depend on
  `electronic-health-record-matcher`, and `electronic-health-record` depends on `electronic-health-record-domain`.
  A single workflow job publishing all three must check whether each version is already published (skipping unchanged
  crates), wait for crates.io index propagation between dependent publishes, and handle Cargo's 2-day
  `publish-age` policy (`CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow` for newly published first-party crates only,
  never for third-party dependencies).
- **Manual fallback:** if the maintainer keeps "Require Trusted Publishing" off, manual `cargo publish` with a
  short-lived personal token remains possible during a GitHub Actions outage; turning it on removes static token risk
  at the cost of depending on GitHub Actions (or also registering GitLab CI as a second Trusted Publisher).

## npm Trusted Publishing and provenance (if a JS/TS package is ever published)

None of the six UIs in this repository are published to npmjs.com today (`"private": true`). Container images are
attested via GitHub artifact attestations (`release.yml`) and SSH-signed OCI archives (`PD-4`).

If a public npm package is ever extracted from this repository:

1. Perform the first manual publish (`npm publish --access public`) so the package exists on npmjs.com.
2. Add a matching `repository` field (`git+https://github.com/electronic-health-records/electronic-health-records.git`)
   to its `package.json`.
3. Configure GitHub Actions as the package's Trusted Publisher on npmjs.com (matching owner, repo, workflow filename,
   and a protected GitHub Environment such as `npm`), and disable classic publish tokens once verified.
4. In the workflow job, grant `permissions: { contents: read, id-token: write }` and run
   `npm publish --provenance --access public` (no `NPM_TOKEN` secret). Consumers can verify with `npm audit signatures`.

## Not done, not verified

- No crates.io or npmjs.com account settings were inspected or modified.
- No GitHub Environment or workflow file was created or edited.
- Exact action commit SHAs for `rust-lang/crates-io-auth-action@v1` were not pinned yet (to be pinned when the
  maintainer decides to adopt).
