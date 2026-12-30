// The privacy notice (`/privacy`): everything this app keeps in the browser, and why. A row per cookie or storage key;
// `tests/unit/privacy.test.ts` fails when the code stores a name this list does not have, or a name here changes in
// the code without changing here. The words are in `strings.ts` (English, the source) and `strings.cy.ts` (Welsh,
// machine-written, not reviewed); other locales read English, as for the rest of the UI.

/** Where a value lives. */
export type Place = "cookie" | "cookieHttpOnly" | "session";

/** One thing kept in the browser. `what`, `when` and `kept` name keys of `TEXT.privacyRows`. */
export interface Kept {
  /** The cookie or storage name, exactly as the code writes it. Over HTTPS the sign-in cookies take a `__Host-` prefix. */
  name: string;
  place: Place;
  /** Key into `TEXT.privacyRows`. */
  row: "theme" | "locale" | "purpose" | "draft" | "login" | "session";
  /** Only when sign-in is turned on. */
  signInOnly: boolean;
  /** Only when the deployment turns the theme cookie on (`EHR_THEME_COOKIE`, CQ-41); the row is hidden otherwise. */
  themeCookieOnly?: boolean;
}

export const KEPT: readonly Kept[] = [
  {
    name: "ehr-theme",
    place: "cookie",
    row: "theme",
    signInOnly: false,
    themeCookieOnly: true,
  },
  { name: "locale", place: "cookie", row: "locale", signInOnly: false },
  { name: "ehr.purpose", place: "session", row: "purpose", signInOnly: false },
  { name: "ehr.draft", place: "session", row: "draft", signInOnly: true },
  {
    name: "ehr_login",
    place: "cookieHttpOnly",
    row: "login",
    signInOnly: true,
  },
  {
    name: "ehr_session",
    place: "cookieHttpOnly",
    row: "session",
    signInOnly: true,
  },
];

/** The rows to show: what this deployment can keep. */
export const keptRows = (themeCookie: boolean): readonly Kept[] =>
  KEPT.filter((k) => themeCookie || !k.themeCookieOnly);
