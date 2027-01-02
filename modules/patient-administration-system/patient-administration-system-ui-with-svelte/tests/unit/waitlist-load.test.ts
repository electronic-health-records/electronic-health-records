import { describe, expect, it, vi } from "vitest";

vi.mock("#lib/server/guard.js", () => ({ requireStaff: () => {} }));
vi.mock("#lib/server/route.js", () => ({
  signedInFetch: (f: unknown) => f,
  fromPas: (p: Promise<unknown>) => p,
}));
const asked: string[] = [];
vi.mock("#lib/server/pas.js", () => ({
  pasArray: (_f: unknown, path: string) => {
    asked.push(path);
    return Promise.resolve([]);
  },
}));

import { load } from "../../src/routes/waitlist/+page.server";

describe("the waiting-list page", () => {
  it("asks for the whole service name, up to the 200 it may have (FR-288)", async () => {
    const service = "s".repeat(200);
    const url = new URL(`http://x/waitlist?service=${service}`);
    await load({ locals: {}, fetch, url } as unknown as Parameters<typeof load>[0]);
    expect(asked).toEqual([`/api/waitlist?service=${service}`]);
  });
});
