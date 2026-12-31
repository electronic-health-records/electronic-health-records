import { error, redirect, type RequestHandler } from "@sveltejs/kit";
import {
  cookieName,
  localeFrom,
  getAuth,
  sameOrigin,
  SESSION_COOKIE,
} from "#lib/auth-instance.js";
import { localizePath } from "#lib/locales.js";
import { forwardedProto } from "#lib/forwarded-proto.js";
import { isHttps } from "#lib/security-headers.js";

export const POST: RequestHandler = async ({ url, cookies, request }) => {
  const auth = getAuth();
  if (!auth) error(404, "not found");
  if (!sameOrigin(request, auth.config.publicUrl))
    error(403, "cross-site request refused");
  const secure = isHttps(url, forwardedProto(request));
  const name = cookieName(SESSION_COOKIE, secure);
  let ended = true;
  try {
    await auth.signOut(cookies.get(name));
  } catch {
    ended = false;
    console.error("sign-out: the session could not be ended on the server");
  } finally {
    // Whatever the store does, this browser stops holding the session (H-025).
    cookies.delete(name, { path: "/", secure });
  }
  // Returned, not thrown with `error()`: a cookie change goes with a returned answer.
  if (!ended)
    return new Response(
      "You are signed out of this browser, but the server could not end the session: the session store did not answer. " +
        "It may stay open until it times out, and so may your sign-in at the identity provider. Close the browser.",
      {
        status: 503,
        headers: { "content-type": "text/plain; charset=utf-8" },
      },
    );
  redirect(303, localizePath("/", localeFrom(cookies)));
};
