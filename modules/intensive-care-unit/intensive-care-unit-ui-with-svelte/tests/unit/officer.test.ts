import { expect, test } from "vitest";
import { officer } from "../../src/lib/officer.js";
import { STRINGS } from "../../src/lib/strings.js";

test("the safety officer is named, absent or unread, and an outage is not absence", () => {
  expect(officer({ clinical_safety_officer: "A Name" })).toBe("A Name");
  expect(officer({ clinical_safety_officer: null })).toBe(STRINGS.noOfficer);
  expect(officer(null)).toBe(STRINGS.officerUnread);
});
