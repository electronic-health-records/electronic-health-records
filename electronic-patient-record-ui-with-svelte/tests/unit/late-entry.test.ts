import { describe, expect, it } from "vitest";
import { lateEntryFromForm, lateEntryText } from "../../src/lib/allergies";

// CA-9: an allergy entered after a downtime says when it was found, beside when it was typed.
describe("late entry", () => {
  it("reads the form's local time on this device and sends it as UTC", () => {
    const got = lateEntryFromForm("2026-12-13T22:15", "downtime");
    expect(got?.source).toBe("downtime");
    expect(got?.occurred_at).toBe(new Date("2026-12-13T22:15").toISOString());
    expect(got?.occurred_at.endsWith("Z")).toBe(true);
  });

  it("refuses a value that is not a date and time, rather than sending nothing", () => {
    for (const bad of ["", "2026-12-13", "13/12/2026 22:15", "soon"]) {
      expect(lateEntryFromForm(bad, "retrospective")).toBeNull();
    }
  });

  it("says when it happened and why it was entered later", () => {
    const text = lateEntryText(
      { occurred_at: "2026-12-13T21:15:00.000000Z", source: "downtime" },
      "UTC",
    );
    expect(text).toContain("2026-12-13 21:15");
    expect(text).toContain("Written on paper during a downtime");
    expect(text).toContain("entered later");
  });
});
