# Changelog

## [Unreleased]

- **Fixed:** every date field was a plain text box with no picker and no format hint, because the design system's text
  input sets its own type over the one it is given.
- **Not done / not verified:** tried in Chromium only.

- **Fixed:** a date field started at the date in UTC, so just after midnight in British summer time it showed the day
  before, and a service dated today was said to be dated after the day of the check.
- **Not done / not verified:** "today" is the server's day, not the reader's; a server left on UTC behaves as before.

## [0.1.0] - 2026-12-20

- **Added:** pages to check a claim, work out a payment plan and work out two measures.
- **Not done / not verified:** no sign-in, no language but English, no pages for charge capture, payments or aged balances;
  no screen reader test by a person; Chromium only.
