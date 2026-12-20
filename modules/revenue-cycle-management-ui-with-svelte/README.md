# Revenue cycle management UI

A SvelteKit 3 front end, with [Lily Design System](https://lilydesignsystem.com/), for the [revenue cycle management service](../revenue-cycle-management-service/revenue-cycle-management-service-with-rust/README.md).

```sh
(cd ../revenue-cycle-management-service/revenue-cycle-management-service-with-rust && cargo run -- start)   # in another terminal
pnpm install
pnpm dev                                # http://localhost:5174
```

`RCM_API_URL` says where the service is; the first value is `http://127.0.0.1:1242`. The browser tests (`pnpm run test:e2e`) build and start
both on ports 4273 and 4274; `PW_PORT` changes them.

**Not for real use.** There is no sign-in, and nothing is stored. Do not enter a real person's details. What it does and does not do
is in the [specification](spec/index.md).
