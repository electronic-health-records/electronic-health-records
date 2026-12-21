# AGENTS.md — intensive-care-unit (UI)

Read [`spec/index.md`](spec/index.md) and the module's [`AGENTS.md`](../AGENTS.md) first.

- **The browser never reaches the service.** Loads and form actions call it on the server (`src/lib/service.ts`).
- **An outage is said, never shown as an empty result** (H-011).
- **An empty field is left out of the request; it is never 0, false or done** (H-010). A drug rate is typed or the form is refused.
- **A reason is typed, not guessed**: not done and not applicable need one.
- Forms work without JavaScript; a test holds it.
- Words live in `src/lib/strings.ts`. Settings are declared in `src/env.ts` and read from `$app/env/private`.
- No inline `style=""`. Controls are Lily's (`@lilydesignsystem/svelte-headless`); `src/app.css` is layout only.
- `WarningCallout` and `ErrorSummary` are alerts. Give a standing notice `role="note"`.
- The rules are the service's. This project decodes a form and shows an answer; it computes no score.
- Not built: sign-in, translations, a theme picker, a flowsheet screen, a container image.
