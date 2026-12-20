# AGENTS.md — Revenue cycle management UI

SvelteKit 3, Svelte 5 runes, Lily Design System. Read [`spec/index.md`](spec/index.md) first.

- **No billing rules here.** `src/lib/forms.ts` reads text; the service decides.
- Call the service only from `src/lib/server/api.ts`, with the platform's `fetch`. SvelteKit's passes on the browser's `Origin`, and the service answers 403.
- Use Lily's components and the theme's `--color-*` tokens. A theme does not set the page background: `src/app.css` does.
- No inline `style=""`: the content policy refuses it.
- Missing is said in words, never shown as zero.
- Gates: `scripts/gates/rcm-ui-*.sh`. `rcm-ui-browser` runs in `--full` and in CI, not in `--fast`.
