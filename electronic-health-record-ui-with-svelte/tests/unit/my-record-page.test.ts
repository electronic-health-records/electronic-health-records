import { cleanup, render, screen, within } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { STRINGS } from "../../src/lib/strings";
import MyRecord from "../../src/routes/my-record/+page.svelte";

vi.mock("$app/state", () => ({
  page: {
    params: {},
    data: { locale: "en-001" },
    url: new URL("http://x/en-001/my-record"),
  },
}));

const record = (id: string, family: string, over: object) => ({
  relationship: "self",
  photo_version: null,
  patient: {
    id,
    version: 1,
    author: "dr-a",
    photo_version: null,
    photo_record_version: 0,
    replaces: [],
    merges: [],
    patient: {
      names: [{ family, given: ["Morgan"] }],
      birth_date: "1980-02-14",
      identifiers: [],
      addresses: [],
      telecom: [],
    },
  },
  ...over,
});

// AD-23, H-020.
describe("my record after a merge", () => {
  let records: unknown[];
  beforeEach(() => {
    vi.stubGlobal(
      "fetch",
      vi.fn(async (url: string) =>
        url.endsWith("/api/me/patients")
          ? new Response(JSON.stringify({ records }))
          : new Response("{}", { status: 403 }),
      ),
    );
  });
  afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
  });

  it("says so on the record that was replaced, and on no other", async () => {
    records = [
      record("p1", "Rivers", { replaced: true }),
      record("p2", "Brooks", { replaced: false }),
      // An API older than the field.
      record("p3", "Lakes", {}),
    ];
    render(MyRecord);
    const old = await screen.findByRole("region", { name: "Rivers, Morgan" });
    expect(within(old).getByText(STRINGS.myRecordReplaced)).toBeTruthy();
    expect(screen.getAllByText(STRINGS.myRecordReplaced)).toHaveLength(1);
  });
});
