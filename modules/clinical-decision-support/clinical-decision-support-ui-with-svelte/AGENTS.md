# AGENTS.md — UI

Read [`spec/index.md`](spec/index.md) first.

- **The browser never reaches the service.** Loads and form actions call it on the server (`src/lib/service.ts`).
- **An outage is said, never shown as an empty result.**
- An empty field is left out of the request; it is never 0 or false.
- Forms work without JavaScript; a test holds it.
- Words live in `src/lib/strings.ts`. Settings are declared in `src/env.ts` and read from `$app/env/private`.
- No inline `style=""`. No card or Markdown from the service is rendered as HTML.
- Controls are Lily's (`@lilydesignsystem/svelte-headless`), styled by Lily's themes; `src/app.css` is layout only.
- `WarningCallout` and `ErrorSummary` are alerts. Give a standing notice `role="note"`.
- Not built: sign-in, translations, a theme picker, a hook simulator, a container image.
