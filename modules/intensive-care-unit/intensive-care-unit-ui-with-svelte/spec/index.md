# UI — Specification

| Page | Does |
|---|---|
| `/` | Says what the project is |
| `/sofa` | Scores the original SOFA from values typed by hand; a missing value gives no total and a floor |
| `/cam-icu` | Screens for delirium with RASS; a patient who cannot be roused is "cannot be assessed" |
| `/bundle` | Counts one day of the ICU Liberation bundle; a blank is unrecorded |
| `/about` | Names the tables the answers follow, what is not built, and the site's Clinical Safety Officer or that there is none |

1. Every page shows the "not for clinical use, adult patients only" notice.
2. Each form posts to its own server, which calls the service. Nothing typed is stored, put in an address or logged by this project's code; answers are `no-store`.
3. An empty field is left out of the request, never sent as 0, false or done. When a catecholamine is running every rate must be typed, because a blank is not read as "not running". A rate other than 0 typed when none is said to be running, or when that is not recorded, stops the calculation, and so does every rate at 0 when one is said to be running. RASS levels are listed from -5 to +4. Not done and not applicable need a reason.
4. A field that does not hold what it should stops the calculation and is named, at the top and beside it. What was typed stays.
5. With no total, the page says so and gives the floor and why each organ was not scored. A RASS of -4 or -5 is never shown as negative.
6. When the service cannot be reached, the page says that nothing was calculated.
7. Controls and themes are the Lily Design System's. The theme follows the device, light or dark, without JavaScript.
8. WCAG 2.2 AA is the target. axe passes in light and dark schemes; no person has tested with assistive technology.

## Not built

A flowsheet screen, a trend view, sign-in, translations (the words are in `src/lib/strings.ts`, in English only), a container image.
