// @vitest-environment node
import { describe, expect, it } from "vitest";
import {
  idleWarning,
  lastActivityAt,
  noteActivity,
  shareActivity,
  tellSignOut,
  WARN_SECONDS,
  type ActivityChannel,
} from "../../src/lib/idle";

describe("idleWarning (CQ-8)", () => {
  const idle = 900;
  it("says nothing while there is time left", () => {
    expect(idleWarning(0, 0, idle)).toBeNull();
    expect(idleWarning((idle - WARN_SECONDS - 1) * 1000, 0, idle)).toBeNull();
  });
  it("warns in the last minutes with the whole minutes left, never fewer than one", () => {
    expect(idleWarning((idle - WARN_SECONDS) * 1000, 0, idle)).toBe(2);
    expect(idleWarning((idle - 61) * 1000, 0, idle)).toBe(2);
    expect(idleWarning((idle - 30) * 1000, 0, idle)).toBe(1);
  });
  it("says 0 once the time is up, and nothing when sign-in is off", () => {
    expect(idleWarning((idle + 5) * 1000, 0, idle)).toBe(0);
    expect(idleWarning(10_000_000, 0, null)).toBeNull();
  });
});

describe("activity in the other tabs of one session (ERV-2)", () => {
  let left = 0;
  const gone = () => {
    left += 1;
  };
  function channel() {
    const posted: unknown[] = [];
    let closed = false;
    const it: ActivityChannel = {
      postMessage: (at) => posted.push(at),
      onmessage: null,
      close: () => (closed = true),
    };
    const hear = (data: unknown) => it.onmessage?.({ data } as MessageEvent);
    return { it, posted, hear, closed: () => closed };
  }
  it("is heard, told, and stops when the page goes", () => {
    noteActivity(1000);
    const c = channel();
    const stop = shareActivity(c.it, () => false, "ann", gone);
    // Loading the page counts.
    expect(c.posted).toEqual([{ at: 1000, who: "ann" }]);
    noteActivity(2000);
    expect(c.posted).toEqual([
      { at: 1000, who: "ann" },
      { at: 2000, who: "ann" },
    ]);
    c.hear({ at: 5000, who: "ann" });
    expect(lastActivityAt()).toBe(5000);
    // What was heard is not told again, or two tabs would never stop.
    expect(c.posted).toHaveLength(2);
    stop();
    expect(c.closed()).toBe(true);
    noteActivity(6000);
    expect(c.posted).toHaveLength(2);
  });
  it("never makes this tab's clock older, or later than now, or something else", () => {
    noteActivity(9000);
    const c = channel();
    const stop = shareActivity(c.it, () => false, "ann", gone);
    for (const data of [
      { at: 8000, who: "ann" },
      { at: Date.now() + 60_000, who: "ann" },
      { at: Number.NaN, who: "ann" },
      "9500",
      9500,
      null,
    ])
      c.hear(data);
    expect(lastActivityAt()).toBe(9000);
    stop();
  });
  it("does not open a page that has closed", () => {
    noteActivity(1000);
    const c = channel();
    const stop = shareActivity(c.it, () => true, "ann", gone);
    c.hear({ at: 5000, who: "ann" });
    expect(lastActivityAt()).toBe(1000);
    stop();
  });
  it("leaves when another tab signs out, or somebody else signed in there", () => {
    noteActivity(1000);
    const c = channel();
    const stop = shareActivity(c.it, () => false, "ann", gone);
    left = 0;
    c.hear({ at: 2000, who: "ann" });
    expect(left).toBe(0);
    c.hear({ at: 3000, who: "bob" });
    expect(left).toBe(1);
    // Somebody else's work keeps nothing of this tab's alive.
    expect(lastActivityAt()).toBe(2000);
    c.hear({ out: true });
    expect(left).toBe(2);
    stop();
  });
  it("tells the other tabs of a sign-out", () => {
    const c = channel();
    const stop = shareActivity(c.it, () => false, "ann", gone);
    tellSignOut();
    expect(c.posted.at(-1)).toEqual({ out: true });
    stop();
    tellSignOut();
    expect(c.posted).toHaveLength(2);
  });
});
