// A submitted secret never comes back in a page (FH-10): what the sign-in form and the emailed link's page answer with
// holds neither the token nor the address, whatever the authentication service does.
import { describe, expect, it, vi } from "vitest";
import { actions } from "../../src/routes/signin/+page.server";
import { load } from "../../src/routes/verify/+page.server";

vi.mock("$app/env/public", () => ({ PUBLIC_MAGIC_LINK_SIGNIN_ENABLED: "" }));

const upstreams: [string, () => Promise<Response>][] = [
  ["is unreachable", () => Promise.reject(new Error("no route: MARKER"))],
  ["refuses", async () => new Response("MARKER", { status: 401 })],
  ["accepts and says little", async () => new Response("MARKER")],
];

describe.each(upstreams)("when the service %s", (name, answer) => {
  it("the sign-in form's answer does not repeat what was sent", async () => {
    const body = new FormData();
    body.set("email", "MARKER@example.test");
    body.set("locale", "MARKER");
    const fetch = vi.fn(answer);
    const url = new URL("https://app.example.test/signin");
    const result = await actions.default!({
      request: new Request(url, { method: "POST", body }),
      fetch,
      url,
    } as unknown as Parameters<NonNullable<typeof actions.default>>[0]);
    expect(fetch).toHaveBeenCalledOnce();
    expect(result).toEqual(
      name.startsWith("accepts")
        ? { sent: true, error: null }
        : { sent: false, error: "failed" },
    );
  });

  it("the emailed link's page does not repeat the token", async () => {
    const fetch = vi.fn(answer);
    const result = await load({
      url: new URL("https://app.example.test/verify?token=MARKER"),
      fetch,
      cookies: { set: vi.fn() },
    } as unknown as Parameters<typeof load>[0]);
    expect(fetch).toHaveBeenCalledOnce();
    expect(result).toHaveProperty("error");
    expect(JSON.stringify(result)).not.toContain("MARKER");
  });
});
