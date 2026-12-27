import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { call, fetchBlob, sendBytes } from "../../src/lib/api";
import { get } from "svelte/store";
import { SLOW_AFTER_MS, slow } from "../../src/lib/waiting";

/** A request that is answered when the test says. */
function held() {
  let answer!: (r: Response) => void;
  const fetch = vi.fn(
    () => new Promise<Response>((resolve) => (answer = resolve)),
  );
  vi.stubGlobal("fetch", fetch);
  return (body = "{}") => answer(new Response(body, { status: 200 }));
}

describe("an answer that is slow to come (VC-4, H-102)", () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => {
    vi.useRealTimers();
    vi.unstubAllGlobals();
  });

  it.each([
    ["a read", () => call("GET", "/x")],
    ["a file", () => fetchBlob("/x")],
    ["raw bytes", () => sendBytes("PUT", "/x", null)],
  ])("is said for %s, and unsaid when it comes", async (_, request) => {
    const answer = held();
    const done = request();
    await vi.advanceTimersByTimeAsync(SLOW_AFTER_MS - 1);
    expect(get(slow)).toBe(false);
    await vi.advanceTimersByTimeAsync(1);
    expect(get(slow)).toBe(true);
    answer();
    await done;
    expect(get(slow)).toBe(false);
  });

  it("is not said for one that answers in time, even long after", async () => {
    const answer = held();
    const done = call("GET", "/x");
    answer();
    await done;
    await vi.advanceTimersByTimeAsync(SLOW_AFTER_MS * 2);
    expect(get(slow)).toBe(false);
  });

  it("is said until the last late one has ended, however it ends", async () => {
    const first = held();
    const one = call("GET", "/one");
    const second = held();
    const two = call("GET", "/two");
    await vi.advanceTimersByTimeAsync(SLOW_AFTER_MS);
    first();
    await one;
    expect(get(slow)).toBe(true);
    second("not json");
    await two;
    expect(get(slow)).toBe(false);
  });

  it("ends when no answer ever comes", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn(
        (_: unknown, init?: RequestInit) =>
          new Promise<Response>((_resolve, reject) =>
            init?.signal?.addEventListener("abort", () =>
              reject(init.signal?.reason),
            ),
          ),
      ),
    );
    const done = call("GET", "/x");
    await vi.advanceTimersByTimeAsync(SLOW_AFTER_MS);
    expect(get(slow)).toBe(true);
    await vi.advanceTimersByTimeAsync(60_000);
    expect((await done).status).toBe(0);
    expect(get(slow)).toBe(false);
  });
});
