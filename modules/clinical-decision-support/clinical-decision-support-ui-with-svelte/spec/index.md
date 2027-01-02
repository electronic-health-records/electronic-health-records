# UI — Specification

| Page | Does |
|---|---|
| `/` | Says what the project is |
| `/knowledge` | Lists each piece of knowledge with its source, limits and reviewer, and names the site's Clinical Safety Officer or says there is none |
| `/news2` | Scores a set of observations typed by hand, and explains it |

1. Every page shows the "not for clinical use" notice.
2. `/news2` posts to its own server, which calls the service. Nothing typed is stored, put in an address or logged by this
   project's code; answers are `no-store`.
- A scored result is shown with the limits and the source of NEWS2, or says that they could not be read (H-015).
3. A field that does not hold a plain decimal number stops the calculation and is named, at the top
   and beside it. What was typed stays.
4. With no score, the page says so, gives the score the patient cannot be below, and shows why each parameter was not
   scored.
5. When the service cannot be reached, the page says that nothing was calculated.
6. Controls and themes are the Lily Design System's. The theme follows the device, light or dark, without JavaScript.
7. WCAG 2.2 AA is the target. axe passes in light and dark schemes; no person has tested with assistive technology.
