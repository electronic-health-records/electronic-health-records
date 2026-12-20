# clinical-decision-support-ui-with-svelte

SvelteKit UI for the [service](../clinical-decision-support-service-with-rust/README.md). Not for clinical use.

```sh
pnpm install
pnpm dev                       # needs the service; CDS_API_URL says where (default http://127.0.0.1:1251)
pnpm run lint && pnpm run check && pnpm run check:tests && pnpm test
pnpm test:e2e                  # builds and starts the real service, so it needs Rust
```

If the browser tests say a browser is missing: `pnpm exec playwright install chromium`.
