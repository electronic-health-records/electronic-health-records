# intensive-care-unit-ui-with-svelte

SvelteKit 3 UI for the [service](../intensive-care-unit-service-with-rust/README.md), on the Lily Design System. **NOT FOR CLINICAL USE.**

```sh
pnpm install
pnpm dev                       # needs the service; ICU_API_URL says where (default http://127.0.0.1:1261)
pnpm run lint && pnpm run check && pnpm run check:tests && pnpm test
pnpm test:e2e                  # builds and starts the real service, so it needs Rust
```

If the browser tests say a browser is missing: `pnpm exec playwright install chromium`. Ports: `PW_PORT` (default 4203) and `PW_API_PORT` (the next one).
