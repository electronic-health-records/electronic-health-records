# Contributing

Thank you. The most useful help now is clinical.

- **Review as a clinician or clinical safety officer.** Nothing here has had clinical review. Corrections to a message, or
  a hazard we missed, are welcome without code ([hazard log](governance/clinical-safety/hazard-log.csv)).
- **Answer the questions in [`RFC.md`](RFC.md).**
- **Report what broke or confused you**: what you did, what you expected, what happened. Never include patient data.
- **Send a change.** Start with an issue for anything larger than a fix.

## Before you send a change

- [ ] Specification, code and test change together ([how](agents/spec-driven-development.md)).
- [ ] The test fails without the change.
- [ ] Clinical content follows [the knowledge rules](agents/knowledge.md): a source you read, its limits, both edges of
      every band tested, and `reviewed_by` empty unless a named clinician reviewed it.
- [ ] The hazard log changes if a clinician could see, decide or sign anything differently. When unsure, it does.
- [ ] No hazard is set to `accepted` or `closed`.
- [ ] `sh scripts/ci-local.sh` passes, and `CHANGELOG.md` says what was not done or not verified.
- [ ] No real personal data or secret anywhere.

## House rules

Oxford spelling with `-ize`. Durations in days say "calendar" or "business". Words on screen live in
`src/lib/strings.ts`. Style by language: [STYLE.md](STYLE.md). If you used an AI tool, say which and what it did.

This project follows the [code of conduct](CODE_OF_CONDUCT.md). Report vulnerabilities through [SECURITY.md](SECURITY.md),
never in public. By contributing you agree to the repository's [licence terms](LICENSE.md).
