// @vitest-environment node
// The sign-in and sign-out routes when the session store does not answer (Redis down).
import { isHttpError, type Cookies } from "@sveltejs/kit";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { Auth } from "../../src/lib/auth";
import { loadOidcConfig } from "../../src/lib/oidc";
import { MemoryBackend } from "../../src/lib/session-backends";
import { SessionStore } from "../../src/lib/session";

const current = vi.hoisted(() => ({ auth: null as unknown }));
vi.mock("#lib/auth-instance.js", async (original) => ({
  ...(await original<object>()),
  getAuth: () => current.auth,
}));
import { GET as login } from "../../src/routes/auth/login/+server";
import { POST as logout } from "../../src/routes/auth/logout/+server";

const ISSUER = "https://id.example/realms/ehr";
const config = loadOidcConfig({
  issuer: ISSUER,
  clientId: "ehr-web",
  publicUrl: "https://ehr.example",
  idleSeconds: "900",
  absoluteSeconds: "28800",
})!;
const discovery = {
  issuer: ISSUER,
  authorization_endpoint: `${ISSUER}/auth`,
  token_endpoint: `${ISSUER}/token`,
};

function authWith(provider: () => Response, backend = new MemoryBackend()) {
  return new Auth(
    config,
    new SessionStore(900, 28800, () => 0, backend),
    (async () => provider()) as typeof fetch,
    () => 0,
  );
}

const cookies = () => ({
  get: vi.fn(() => "MARKER-session"),
  set: vi.fn(),
  delete: vi.fn(),
});

async function call(
  handler: typeof login,
  url: string,
  jar: ReturnType<typeof cookies>,
  init?: RequestInit,
): Promise<unknown> {
  return Promise.resolve(
    handler({
      url: new URL(url),
      request: new Request(url, init),
      cookies: jar as unknown as Cookies,
    } as unknown as Parameters<typeof login>[0]),
  ).catch((e: unknown) => e);
}

async function loginError() {
  const thrown = await call(login, "https://ehr.example/auth/login", cookies());
  if (!isHttpError(thrown)) throw new Error("expected an HTTP error");
  return { status: thrown.status, message: thrown.body.message };
}

describe("a sign-in that cannot be started says which part failed", () => {
  beforeEach(() => {
    current.auth = null;
  });

  it("names the identity provider when it is the provider", async () => {
    current.auth = authWith(() => new Response("no", { status: 500 }));
    expect(await loginError()).toEqual({
      status: 502,
      message: "The identity provider is not reachable.",
    });
  });

  it("does not blame the identity provider for the session store", async () => {
    const backend = new MemoryBackend();
    backend.putAttempt = async () => {
      throw new Error("connect ECONNREFUSED");
    };
    current.auth = authWith(() => Response.json(discovery), backend);
    const said = await loginError();
    expect(said.status).toBe(503);
    expect(said.message).toContain("session store");
    expect(said.message).not.toContain("identity provider");
  });
});

describe("sign-out", () => {
  // Outside SvelteKit's server build, `redirect` reads the page's origin.
  beforeEach(() =>
    vi.stubGlobal("window", {
      location: { origin: "https://ehr.example" },
    }),
  );
  afterEach(() => vi.unstubAllGlobals());

  const post = (jar: ReturnType<typeof cookies>) =>
    call(logout, "https://ehr.example/auth/logout", jar, {
      method: "POST",
      headers: { origin: "https://ehr.example" },
    });

  it("removes the cookie and goes to the first page", async () => {
    current.auth = authWith(() => Response.json(discovery));
    const jar = cookies();
    const out = await post(jar);
    expect(out).toMatchObject({ status: 303 });
    expect(jar.delete).toHaveBeenCalledOnce();
  });

  it("removes the cookie when the session store does not answer, and says what may remain", async () => {
    const backend = new MemoryBackend();
    backend.deleteSession = async () => {
      throw new Error("connect ECONNREFUSED");
    };
    current.auth = authWith(() => Response.json(discovery), backend);
    const log = vi.spyOn(console, "error").mockImplementation(() => {});
    const jar = cookies();
    // Returned, not thrown: SvelteKit sends a cookie change with a returned answer, not with a thrown error.
    const answer = await post(jar);
    expect(jar.delete).toHaveBeenCalledOnce();
    expect(jar.delete.mock.calls[0]).toEqual([
      expect.stringContaining("ehr_session"),
      { path: "/", secure: true },
    ]);
    expect(answer).toBeInstanceOf(Response);
    const said = answer as Response;
    expect(said.status).toBe(503);
    expect(await said.text()).toContain("may stay open");
    expect(JSON.stringify(log.mock.calls)).not.toContain("MARKER");
    log.mockRestore();
  });
});
