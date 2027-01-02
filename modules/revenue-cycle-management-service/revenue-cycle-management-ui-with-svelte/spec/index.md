# Revenue cycle management UI: specification

Version 0.1.0, 2026-12-20. SvelteKit 3, Svelte 5 and Lily Design System, over the [service](../../revenue-cycle-management-service-with-rust/spec/index.md). It is not part
of the clinician UI, and neither links to the other.

## Pages

| Path | What it does |
|---|---|
| `/` | Checks a claim of up to three lines and lists what stops it |
| `/payment-plans` | Splits a balance into monthly instalments |
| `/measures` | Claims accepted first time, and days in receivables |

## Rules

| Id | Rule | Test |
|---|---|---|
| RCU-1 | The browser never calls the service; the UI's server does, from form actions. Pages work with no JavaScript. | `with no JavaScript: a claim is still checked` |
| RCU-2 | The UI reads what was typed and decides no billing rule. Amounts become minor units with no floating point. | `tests/unit/forms.test.ts` |
| RCU-3 | A cover status left at "Not known" is sent as unknown, never as active. | `unknown cover stops a claim, and active cover lets it go` |
| RCU-4 | A field that cannot be read is named in a summary that takes focus and links to it. | `a field that cannot be read is named and linked` |
| RCU-5 | The service's refusal is shown, with the line and field it points at. If it does not answer, the page says nothing was worked out. | `the service's refusal is shown` (the refusal only) |
| RCU-6 | No figure is shown as zero when there was nothing to measure. | `nothing sent is no rate, not zero` |
| RCU-7 | Every page passes axe's rules in Lily's light and dark themes, fits 320 CSS pixels, and breaks no content policy. The device chooses the theme. | `every page is accessible, narrow, themed and within its policy` |
| RCU-8 | A finding the UI has no words for is shown by its name, never hidden. | `says a finding in words, and shows one it does not know` |
| RCU-9 | A date is asked for with a date field. | `a date is asked for with a date field, not a text box` |

Currencies are GBP, EUR and USD, which have two decimal places. The browser tests start the real service; nothing is stubbed.

## Not built

Pages for charge capture, moving a claim on, posting payments and aged balances, which the service has. Modifiers, bundles and
agreements in advance on the claim form. Sign-in, languages other than English, a theme control, a container image.

## Not verified

No person has tested it with a screen reader, and no billing professional has used it. Only Chromium was run.
