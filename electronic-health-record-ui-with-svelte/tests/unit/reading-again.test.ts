// @vitest-environment node
import { afterEach, describe, expect, it, vi } from "vitest";
import { noAnswer, wouldLose } from "../../src/lib/data-age";
import { ListRead, PartReads } from "../../src/lib/list-read.svelte";

const s = (status: number) => ({ status });

describe("reading a list again (EC-12, H-016)", () => {
  it("keeps the list that is shown when there is no answer, with the time it was read", () => {
    const read = new ListRead();
    expect(read.keeps(200, false)).toBe(false);
    const at = read.at;
    expect(at).toBeInstanceOf(Date);
    for (const status of [0, 429, 500]) {
      expect(read.keeps(status, true)).toBe(true);
      expect([read.at, read.failed]).toEqual([at, true]);
    }
    expect(read.keeps(200, true)).toBe(false);
    expect(read.failed).toBe(false);
  });

  it("does not keep a list that may not be shown, nor one that is not there", () => {
    const read = new ListRead();
    read.keeps(200, false);
    expect(read.keeps(403, true)).toBe(false);
    expect(read.at).toBeNull();
    read.keeps(200, false);
    // Another team was chosen: nothing is shown, so there is nothing to keep.
    expect(read.keeps(0, false)).toBe(false);
    expect([read.at, read.failed]).toEqual([null, false]);
  });
});

describe("reading a part of an open page again (AD-3, H-016)", () => {
  afterEach(() => void vi.useRealTimers());

  it("keeps the part that is shown when there is no answer, and says since when", () => {
    vi.useFakeTimers({ now: 1_000 });
    const parts = new PartReads();
    const shown = parts.first("allergies", s(200));
    expect(parts.failed).toBe(false);
    vi.setSystemTime(61_000);
    for (const status of [0, 429, 503])
      expect(parts.again("allergies", shown, s(status))).toBe(shown);
    expect(parts.failed).toBe(true);
    // The rest of the page was read a minute later: the page is as old as its oldest part.
    expect(parts.since(new Date(61_000))?.getTime()).toBe(1_000);
    expect(parts.since(null)).toBeNull();
    const fresh = s(200);
    expect(parts.again("allergies", shown, fresh)).toBe(fresh);
    expect(parts.failed).toBe(false);
    expect(parts.since(new Date(61_000))?.getTime()).toBe(61_000);
  });

  it("takes any real answer, and a failure where nothing was shown", () => {
    const parts = new PartReads();
    const refused = s(403);
    expect(parts.again("a", s(200), refused)).toBe(refused);
    for (const shown of [null, undefined, s(500)]) {
      const failed = s(503);
      expect(parts.again("a", shown, failed)).toBe(failed);
    }
    expect(parts.failed).toBe(false);
  });

  it("a reading somebody asked for shows its failure, and nothing is kept once the page is emptied", () => {
    const parts = new PartReads();
    const failed = s(500);
    expect(parts.first("a", failed)).toBe(failed);
    parts.again("b", s(200), s(0));
    expect(parts.failed).toBe(true);
    parts.forget();
    expect(parts.failed).toBe(false);
  });

  it("a part that is no longer on the page warns of nothing", () => {
    const parts = new PartReads();
    parts.again("a", s(200), s(0));
    parts.again("b", s(200), s(0));
    parts.only(["b"]);
    expect(parts.failed).toBe(true);
    parts.only([]);
    expect(parts.failed).toBe(false);
  });
});

describe("reading a page again (EC-12, H-016)", () => {
  it("takes no answer, a failure and a busy service as saying nothing about the record", () => {
    expect([0, 429, 500, 503].every(noAnswer)).toBe(true);
    expect([200, 401, 403, 404].some(noAnswer)).toBe(false);
  });

  it("would lose a list that was answered before and is not now", () => {
    expect(wouldLose([s(200), s(200)], [s(200), s(0)])).toBe(true);
    expect(wouldLose([s(403)], [s(503)])).toBe(true);
  });

  it("loses nothing when all is answered, also when the answer is that it may not be shown", () => {
    expect(wouldLose([s(200), s(200)], [s(200), s(403)])).toBe(false);
  });

  it("is not held back by a list that had no answer before either", () => {
    expect(wouldLose([s(500), null, s(200)], [s(500), s(0), s(200)])).toBe(
      false,
    );
  });
});
