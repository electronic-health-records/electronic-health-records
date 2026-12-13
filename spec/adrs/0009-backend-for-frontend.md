# ADR 0009: The browser holds no token

**Status:** In force.

## Context

A token in the browser can be read by any script that runs in the page.

## Decision

The SvelteKit server is a backend-for-frontend: it keeps the tokens in its own memory, gives the browser an `httpOnly` session cookie, and forwards only `/api/` paths to the service.

## Consequences

A cross-site script cannot take a token. The UI server holds state, so it needs a session store to run more than one copy.

## Source

[UI spec, "BFF"](../../electronic-patient-record-ui-with-svelte/spec/index.md); [plan.md §6.1](../../plan.md).
