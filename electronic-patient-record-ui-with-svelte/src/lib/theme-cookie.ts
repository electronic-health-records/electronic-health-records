// The one place that reads the theme cookie's setting (CQ-41), so the server, the picker and the privacy page agree.
import * as env from "$app/env/private";
import {
  normalizeTheme,
  THEME_COOKIE,
  themeCookieSetting,
  type Theme,
} from "./theme.js";

export const themeCookieOn = (): boolean =>
  themeCookieSetting(env.EPR_THEME_COOKIE);

/** The theme this browser kept. With the cookie off it is not read, and the page follows the device. */
export const keptTheme = (cookies: {
  get(name: string): string | undefined;
}): Theme =>
  themeCookieOn() ? normalizeTheme(cookies.get(THEME_COOKIE)) : "system";
