# Revenue cycle management service

A REST service over the [`revenue-cycle-management`](../../revenue-cycle-management/README.md) library, built with Axum and `axa`. It checks claims, posts
payments and works out balances. It stores nothing and has no sign-in, so it does not start in production.

```sh
cargo run -- start        # http://127.0.0.1:1242; PORT and BINDING change it
cargo run -- check        # the settings, checked
curl -s http://127.0.0.1:1242/api/payment-plans -H 'content-type: application/json' \
  -d '{"balance":{"minor":10000,"currency":"GBP"},"count":3,"first_due":"2026-01-31"}'
```

Amounts are whole minor units, such as pence. The endpoints and what is not built are in the [specification](spec/index.md).

**Not for real use.** Do not send a real person's details. No billing professional has reviewed it.
