import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { createRawSnippet } from "svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const auth = vi.hoisted(() => ({
  getAuth: vi.fn((): unknown => ({
    config: { publicUrl: "https://ehr.example" },
  })),
  sameOrigin: vi.fn(() => true),
}));
vi.mock("#lib/auth-instance.js", () => auth);
vi.mock("$app/state", () => ({
  page: {
    params: {},
    data: { locale: "en-001", signIn: { user: null, idleSeconds: 900 } },
    url: new URL("http://x/en-001/patients"),
  },
}));
vi.mock("$app/navigation", () => ({
  afterNavigate: vi.fn(),
  beforeNavigate: vi.fn(),
  goto: vi.fn(),
}));

import Layout from "../../src/routes/+layout.svelte";
import { POST } from "../../src/routes/auth/keepalive/+server";
import { noteActivity } from "../../src/lib/idle";
import { STRINGS } from "../../src/lib/strings";

// AD-18, H-025: the page, and what is typed in it, is taken away only when the server says the session is over.
describe("Stay signed in", () => {
  let answer: () => Promise<Response>;
  beforeEach(async () => {
    vi.useFakeTimers({ now: 1_000_000_000 });
    answer = async () => new Response("{}", { status: 404 });
    vi.stubGlobal(
      "fetch",
      vi.fn(() => answer()),
    );
    render(Layout, {
      children: createRawSnippet(() => ({
        render: () => '<label>Note <input id="note" /></label>',
      })),
    });
    await vi.advanceTimersByTimeAsync(0);
    noteActivity(Date.now() - 800_000); // what loading the page asked for was long ago: 100 s left
    await vi.advanceTimersByTimeAsync(15_000); // the next look at the clock
  });
  afterEach(() => {
    cleanup();
    vi.useRealTimers();
    vi.unstubAllGlobals();
  });
  const note = () => document.querySelector<HTMLInputElement>("#note");
  const press = async () => {
    await fireEvent.click(
      screen.getByRole("button", { name: STRINGS.staySignedIn }),
    );
    await vi.advanceTimersByTimeAsync(0);
  };
  const said = () => screen.queryByText(STRINGS.stayFailed);

  it("keeps the page and the typing when nobody could say, and can be pressed again", async () => {
    note()!.value = "seen at home";
    for (const failure of [
      async () => {
        throw new TypeError("fetch failed");
      },
      async () => new Response(null, { status: 503 }),
      async () => new Response(null, { status: 502 }),
    ]) {
      answer = failure;
      await press();
      expect(said()).not.toBeNull();
      expect(note()?.value).toBe("seen at home");
    }
    answer = async () => new Response(null, { status: 204 });
    await press();
    expect(said()).toBeNull();
    expect(screen.queryByText(STRINGS.staySignedIn)).toBeNull();
    expect(note()?.value).toBe("seen at home");
  });

  it("hides the page on a 401, and does not bring it back", async () => {
    answer = async () => new Response(null, { status: 401 });
    await press();
    expect(note()).toBeNull();
    expect(screen.queryByText(STRINGS.idleEnded)).not.toBeNull();
    await vi.advanceTimersByTimeAsync(16_000); // the page's own clock still had time left
    expect(note()).toBeNull();
  });

  it("hides the page at the limit even when the server cannot be reached", async () => {
    answer = async () => new Response(null, { status: 503 });
    await press();
    expect(note()).not.toBeNull();
    await vi.advanceTimersByTimeAsync(120_000);
    expect(note()).toBeNull();
  });
});

describe("POST /auth/keepalive", () => {
  const status = async (locals: object) =>
    (
      (await POST({
        request: new Request("https://ehr.example/auth/keepalive", {
          method: "POST",
        }),
        locals,
      } as never)) as Response
    ).status;

  it("says 401 only when there is no session, and 503 when the store cannot be asked", async () => {
    expect(await status({ user: { subject: "s", name: null } })).toBe(204);
    expect(await status({ user: null, sessionUnavailable: false })).toBe(401);
    expect(await status({ user: null, sessionUnavailable: true })).toBe(503);
  });

  it("refuses another site, and is not there without sign-in", async () => {
    auth.sameOrigin.mockReturnValueOnce(false);
    await expect(status({ user: null })).rejects.toMatchObject({ status: 403 });
    auth.getAuth.mockReturnValueOnce(null);
    await expect(status({ user: null })).rejects.toMatchObject({ status: 404 });
  });
});
