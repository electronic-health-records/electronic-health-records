import * as env from "$app/env/private";
import { getAuth } from "#lib/auth-instance.js";
import { environmentNotice } from "#lib/environment.js";
import { keptTheme, themeCookieOn } from "#lib/theme-cookie.js";
import type { LayoutServerLoad } from "./$types";

// Only whether sign-in exists, who is signed in and the idle limit (for the warning); never a token. And the theme
// this browser chose (TH-1), so the control shows it from the first render. And which system this is (H-101), checked
// here so that no deployer text reaches the page unchecked.
export const load: LayoutServerLoad = ({ locals, cookies }) => ({
  theme: keptTheme(cookies),
  themeCookie: themeCookieOn(),
  environment: environmentNotice(env.EHR_ENVIRONMENT),
  signIn: {
    enabled: getAuth() !== null,
    subject: locals.user?.subject ?? null,
    name: locals.user?.name ?? locals.user?.subject ?? null,
    idleSeconds: locals.user ? (getAuth()?.config.idleSeconds ?? null) : null,
  },
});
