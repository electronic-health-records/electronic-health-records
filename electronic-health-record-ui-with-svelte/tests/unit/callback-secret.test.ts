// @vitest-environment node
// A submitted secret never comes back in a page (FH-10): the provider sends the browser here with a one-time code and a
// state, and a sign-in that fails must not repeat either, nor the reason, which can hold them.
import { isHttpError, type Cookies } from "@sveltejs/kit";
import { describe, expect, it, vi } from "vitest";

const finishLogin = vi.hoisted(() => vi.fn());
vi.mock("#lib/auth-instance.js", async (original) => ({
  ...(await original<object>()),
  getAuth: () => ({ finishLogin, config: { absoluteSeconds: 60 } }),
}));
import { GET } from "../../src/routes/auth/callback/+server";

describe("a failed sign-in", () => {
  it("repeats neither the code, nor the state, nor the reason", async () => {
    const log = vi.spyOn(console, "error").mockImplementation(() => {});
    finishLogin.mockRejectedValue(new Error("refused MARKER-reason"));
    const url = new URL(
      "https://ehr.example/auth/callback?code=MARKER-code&state=MARKER-state&error=MARKER-error",
    );
    const thrown: unknown = await Promise.resolve(
      GET({
        url,
        request: new Request(url),
        cookies: {
          get: () => "MARKER-login",
          delete: () => {},
        } as unknown as Cookies,
      } as unknown as Parameters<typeof GET>[0]),
    ).catch((e: unknown) => e);
    expect(finishLogin.mock.calls[0]![1].code).toBe("MARKER-code");
    if (!isHttpError(thrown)) throw new Error("expected an HTTP error");
    expect(thrown.status).toBe(400);
    expect(JSON.stringify(thrown.body)).not.toContain("MARKER");
    expect(JSON.stringify(log.mock.calls)).not.toContain("MARKER");
  });
});
