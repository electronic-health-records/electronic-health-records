import { cleanup, render, screen } from "@testing-library/svelte";
import { readFileSync, readdirSync } from "node:fs";
import { afterEach, describe, expect, it } from "vitest";
import AllergySection from "../../src/lib/AllergySection.svelte";
import { STRINGS } from "../../src/lib/strings";
import WrittenUnseen from "../../src/lib/WrittenUnseen.svelte";

afterEach(() => {
  cleanup();
});

describe("an entry written by somebody who could not see the record (H-108)", () => {
  it.each([undefined, null, {}, { written_unseen: false }])(
    "%j is not marked",
    (of) => {
      render(WrittenUnseen, { of });
      expect(screen.queryByRole("note")).toBeNull();
    },
  );

  it("is marked, on the entry and on the statement that there are none", () => {
    const entry = (id: string, more: object) => ({
      id,
      patient_id: "p1",
      version: 1,
      author: "a",
      allergy: { substance: id, status: "active" },
      ...more,
    });
    const shown = (statement: object | null, seen: object) => {
      cleanup();
      render(
        AllergySection as never,
        {
          patientId: "p1",
          data: {
            allergies: [entry("e1", seen), entry("e2", {})],
            statement,
            summary: { state: "not-recorded", inactive: 0 },
          },
          onchange: async () => {},
        } as never,
      );
      return screen.queryAllByText(STRINGS.writtenUnseen).length;
    };
    const none = { no_known_allergies: true, version: 1, author: "a" };
    expect(shown(null, {})).toBe(0);
    expect(shown(null, { written_unseen: true })).toBe(1);
    expect(shown({ ...none, written_unseen: true }, {})).toBe(1);
    expect(shown(none, {})).toBe(0);
  });

  // A section that keeps its form when a refusal closes it can be written blind, so it must draw the mark.
  it("every section that can be written unseen draws the mark", () => {
    const lib = `${process.cwd()}/src/lib/`;
    const blind = readdirSync(lib)
      .filter((f) => f.endsWith("Section.svelte"))
      .map((f) => [f, readFileSync(lib + f, "utf8")] as const)
      .filter(([, text]) => text.includes("<WriteUnseen"));
    expect(blind.length).toBeGreaterThan(10);
    expect(
      blind.filter(([, text]) => !text.includes("<WrittenUnseen")),
    ).toEqual([]);
  });
});

// H-108: the summary and emergency sheets show entries too, and are what is printed and taken to the bedside.
describe("the sheets that repeat entries draw the mark (H-108)", () => {
  it.each([
    ["routes/patients/[id]/summary/+page.svelte", ["a", "o"]],
    ["routes/patients/[id]/emergency/+page.svelte", ["r"]],
    ["lib/ImplantsGlance.svelte", ["i"]],
    ["lib/ProblemsGlance.svelte", ["s"]],
  ])("%s", (path, entries) => {
    const text = readFileSync(`${process.cwd()}/src/${path}`, "utf8");
    for (const of of entries)
      expect(text).toContain(`<WrittenUnseen of={${of}} />`);
  });
});
