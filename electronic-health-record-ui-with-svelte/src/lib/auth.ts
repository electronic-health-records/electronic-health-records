// The sign-in flow itself: discovery, the authorization redirect, the code
// exchange, refresh and sign-out. It takes its config, store and `fetch` as
// arguments so tests can drive it with a stub identity provider; the SvelteKit
// wiring is in `auth-instance.ts`.
//
// The ID token is decoded, not signature-checked. That is allowed when it comes
// straight from the token endpoint over TLS (OIDC Core 3.1.3.7), and nothing
// here trusts it for access: the API verifies the access token on every call.
import {
  authorizeUrl,
  challengeFor,
  checkIdToken,
  decodeJwtPayload,
  isSecureOrLoopback,
  randomToken,
  safeReturnTo,
  type Endpoints,
  type OidcConfig,
} from "./oidc.js";
import type { Session, SessionStore } from "./session.js";

export class AuthError extends Error {
  constructor(
    message: string,
    /** The OAuth `error` code the provider answered with, if any (e.g. `invalid_grant`). */
    readonly code?: string,
  ) {
    super(message);
  }
}

/** The provider could not be reached or answered badly: the session is kept and the caller may retry. */
export class AuthUnavailableError extends Error {}

/** The session store (Redis) failed, which is not the identity provider's doing. */
export class SessionStoreError extends Error {}

/** Refresh the access token when it has less than this long to live. */
export const REFRESH_MARGIN_SECONDS = 30;
const TIMEOUT_MS = 10_000;
/** Longer than the two requests a refresh may make (discovery and the token), each of `TIMEOUT_MS`. */
const REFRESH_TURN_SECONDS = 25;
const TURN_POLL_MS = 100;

export class Auth {
  private endpointsPromise: Promise<Endpoints> | null = null;
  private refreshing = new Map<string, Promise<string | null>>();

  constructor(
    readonly config: OidcConfig,
    readonly store: SessionStore,
    private fetchFn: typeof fetch = fetch,
    private now: () => number = () => Math.floor(Date.now() / 1000),
  ) {}

  private endpoints(): Promise<Endpoints> {
    this.endpointsPromise ??= this.discover().catch((e) => {
      this.endpointsPromise = null; // try again on the next request
      throw e;
    });
    return this.endpointsPromise;
  }

  private async discover(): Promise<Endpoints> {
    const res = await this.fetchFn(
      `${this.config.issuer}/.well-known/openid-configuration`,
      {
        signal: AbortSignal.timeout(TIMEOUT_MS),
      },
    );
    if (!res.ok) throw new AuthError(`discovery failed: ${res.status}`);
    const doc = (await res.json()) as Partial<Endpoints>;
    if (doc.issuer !== this.config.issuer)
      throw new AuthError("discovery issuer mismatch");
    for (const key of ["authorization_endpoint", "token_endpoint"] as const) {
      const value = doc[key];
      if (typeof value !== "string" || !isSecureOrLoopback(new URL(value))) {
        throw new AuthError(`discovery ${key} is missing or insecure`);
      }
    }
    return doc as Endpoints;
  }

  /** Starts a sign-in. Returns the id for the login cookie and the URL to send the browser to. */
  async startLogin(
    returnTo: string | null,
  ): Promise<{ loginId: string; url: string }> {
    const endpoints = await this.endpoints();
    const verifier = randomToken(48);
    const state = randomToken();
    const nonce = randomToken();
    let loginId: string;
    try {
      loginId = await this.store.beginLogin({
        state,
        nonce,
        verifier,
        returnTo: safeReturnTo(returnTo),
      });
    } catch (e) {
      throw new SessionStoreError("the sign-in could not be kept", {
        cause: e,
      });
    }
    const url = authorizeUrl(this.config, endpoints, {
      state,
      nonce,
      challenge: await challengeFor(verifier),
    });
    return { loginId, url };
  }

  /** Completes a sign-in from the callback. Returns the new session and where to send the reader. */
  async finishLogin(
    loginId: string | undefined,
    params: { code: string | null; state: string | null; error: string | null },
  ): Promise<{ session: Session; returnTo: string }> {
    const attempt = await this.store.takeLogin(loginId); // single use, even on failure
    if (!attempt) throw new AuthError("no sign-in in progress");
    if (params.error)
      throw new AuthError("the identity provider refused the sign-in");
    if (!params.code || !params.state || params.state !== attempt.state)
      throw new AuthError("state mismatch");

    const endpoints = await this.endpoints();
    const token = await this.tokenRequest(endpoints, {
      grant_type: "authorization_code",
      code: params.code,
      redirect_uri: `${this.config.publicUrl}/auth/callback`,
      code_verifier: attempt.verifier,
    });
    const claims = decodeJwtPayload(token.id_token ?? "");
    const problem = checkIdToken(claims, {
      issuer: this.config.issuer,
      clientId: this.config.clientId,
      nonce: attempt.nonce,
    });
    if (problem) throw new AuthError(problem);

    const session = await this.store.create({
      accessToken: token.access_token,
      refreshToken: token.refresh_token ?? null,
      idToken: token.id_token ?? null,
      accessExpiresAt: this.now() + token.expires_in,
      subject: String(claims!.sub),
      name: typeof claims!.name === "string" ? claims!.name : null,
    });
    return { session, returnTo: attempt.returnTo };
  }

  private fresh(session: Session): boolean {
    return session.accessExpiresAt - this.now() > REFRESH_MARGIN_SECONDS;
  }

  /**
   * The access token to send to the API, refreshed if it is about to expire.
   * Null means the session is over (and has been removed).
   */
  async accessToken(session: Session): Promise<string | null> {
    if (this.fresh(session)) return session.accessToken;
    let pending = this.refreshing.get(session.id);
    if (!pending) {
      // One refresh at a time per session: refresh tokens may rotate.
      pending = this.refresh(session.id).finally(() =>
        this.refreshing.delete(session.id),
      );
      this.refreshing.set(session.id, pending);
    }
    // The token itself, not `session`: with a shared store each request holds its own copy (AD-13).
    return pending;
  }

  /**
   * The new access token; null when the session is over: signed out meanwhile, or the provider has
   * refused the refresh token for good (`invalid_grant`, or none held), in which case it is deleted.
   * Any other failure (network, timeout, a 5xx, a malformed answer) throws `AuthUnavailableError` and
   * keeps the session, so a provider blip does not sign every clinician out.
   */
  private async refresh(id: string): Promise<string | null> {
    try {
      // Another replica may be refreshing it: wait for the turn, then look at what it left.
      for (let waited = 0; waited <= REFRESH_TURN_SECONDS * 1000;) {
        const endTurn = await this.store.takeRefreshTurn(
          id,
          REFRESH_TURN_SECONDS,
        );
        if (endTurn) {
          try {
            return await this.refreshInTurn(id);
          } finally {
            await endTurn().catch(() => {}); // it ends by itself
          }
        }
        await new Promise((done) => setTimeout(done, TURN_POLL_MS));
        waited += TURN_POLL_MS;
      }
      throw new Error("another replica is still refreshing the session");
    } catch (e) {
      throw new AuthUnavailableError("sign-in service unavailable", {
        cause: e,
      });
    }
  }

  private async refreshInTurn(id: string): Promise<string | null> {
    const session = await this.store.get(id, { activity: false });
    if (!session) return null;
    if (this.fresh(session)) return session.accessToken; // another replica has just done it
    if (!session.refreshToken) {
      await this.store.delete(id);
      return null;
    }
    let token;
    try {
      token = await this.tokenRequest(await this.endpoints(), {
        grant_type: "refresh_token",
        refresh_token: session.refreshToken,
      });
    } catch (e) {
      if (!(e instanceof AuthError && e.code === "invalid_grant")) throw e;
      await this.store.delete(id);
      return null;
    }
    const refreshToken = token.refresh_token ?? session.refreshToken;
    const kept = await this.store.update(id, (s) => {
      s.accessToken = token.access_token;
      s.refreshToken = refreshToken;
      s.accessExpiresAt = this.now() + token.expires_in;
      return true;
    });
    if (kept) return token.access_token;
    // Signed out while the provider answered: the sign-out ended the old refresh token, so end this one.
    await this.endAtProvider(refreshToken);
    return null;
  }

  /**
   * Ends the session here at once, then asks the provider to end its own
   * (back-channel, so the browser is never redirected away). A provider
   * failure does not keep the reader signed in here.
   */
  async signOut(sessionId: string | undefined): Promise<void> {
    const session = await this.store.delete(sessionId);
    if (session?.refreshToken) await this.endAtProvider(session.refreshToken);
  }

  private async endAtProvider(refreshToken: string): Promise<void> {
    try {
      const endpoints = await this.endpoints();
      if (!endpoints.end_session_endpoint) return;
      await this.fetchFn(endpoints.end_session_endpoint, {
        method: "POST",
        headers: { "content-type": "application/x-www-form-urlencoded" },
        body: new URLSearchParams({
          client_id: this.config.clientId,
          refresh_token: refreshToken,
        }),
        signal: AbortSignal.timeout(TIMEOUT_MS),
      });
    } catch {
      // Best effort: the local session is already gone.
    }
  }

  private async tokenRequest(
    endpoints: Endpoints,
    form: Record<string, string>,
  ): Promise<{
    access_token: string;
    refresh_token?: string;
    id_token?: string;
    expires_in: number;
  }> {
    const res = await this.fetchFn(endpoints.token_endpoint, {
      method: "POST",
      headers: { "content-type": "application/x-www-form-urlencoded" },
      body: new URLSearchParams({ client_id: this.config.clientId, ...form }),
      signal: AbortSignal.timeout(TIMEOUT_MS),
    });
    if (!res.ok) {
      let code: string | undefined;
      try {
        const err = (await res.json()) as { error?: unknown };
        if (typeof err.error === "string") code = err.error;
      } catch {
        // No JSON body: a gateway error page, say. Not a refusal of the grant.
      }
      throw new AuthError(`token endpoint returned ${res.status}`, code);
    }
    const body = (await res.json()) as Record<string, unknown>;
    if (
      typeof body.access_token !== "string" ||
      typeof body.expires_in !== "number"
    ) {
      throw new AuthError("token response is malformed");
    }
    return body as {
      access_token: string;
      refresh_token?: string;
      id_token?: string;
      expires_in: number;
    };
  }
}
