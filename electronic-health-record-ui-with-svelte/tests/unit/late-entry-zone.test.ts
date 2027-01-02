// A late entry's time is said on the site clock, as the other times beside it are, whatever the reader's device is set to.
import { cleanup, render } from "@testing-library/svelte";
import { afterEach, expect, it, vi } from "vitest";

vi.mock("$app/env", () => ({ browser: true }));

import AllergySection from "../../src/lib/AllergySection.svelte";

afterEach(cleanup);

it("says when an allergy happened in the site's zone", () => {
  const { container } = render(AllergySection, {
    patientId: "p1",
    siteZone: "Pacific/Auckland",
    onchange: () => {},
    data: {
      allergies: [
        {
          id: "a1",
          patient_id: "p1",
          version: 1,
          author: "dr-a",
          recorded_at: "2026-12-14T08:00:00Z",
          allergy: {
            substance: "Latex",
            status: "active",
            late_entry: {
              occurred_at: "2026-12-13T22:15:00Z",
              source: "downtime",
            },
          },
        },
      ],
      statement: null,
      summary: "recorded",
    },
  });
  expect(
    container.querySelector('[data-testid="late-entry"], li')?.textContent ??
      "",
  ).toContain("2026-12-14 11:15");
});
