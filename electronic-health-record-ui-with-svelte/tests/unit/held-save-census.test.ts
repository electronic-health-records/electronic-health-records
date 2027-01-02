// @vitest-environment node
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

// A reply to a save acts on whatever form is open when it arrives. So in a component that saves, every button that is
// not a form's submit is off while a save is out, or is named here as one that opens, closes and changes no form.
const HARMLESS = [
  "toggleHistory(o)", // shows an entry's versions
  "(showTrend = !showTrend)", // shows the trend
  "standingOpen = !standingOpen", // shows what is due
  "criteriaOpen = !criteriaOpen", // shows what the criteria say
  "(all = true)", // shows the older entries
  "loadPatient()", // reads again
  "showRelatives(at)", // reads again
  // The page cannot know that a section below it is saving: not done.
  "onclick={another}",
];

function components(dir: string, out: string[] = []): string[] {
  for (const name of readdirSync(dir)) {
    const p = join(dir, name);
    if (statSync(p).isDirectory()) components(p, out);
    else if (p.endsWith(".svelte")) out.push(p);
  }
  return out;
}

describe("while a save is out", () => {
  const saving = components(join(process.cwd(), "src")).filter((p) =>
    readFileSync(p, "utf8").includes("new Busy()"),
  );

  it("found the components that save", () => {
    expect(saving.length).toBeGreaterThan(20);
  });

  it("no button swaps a form under the reply", () => {
    const open: string[] = [];
    for (const path of saving) {
      const source = readFileSync(path, "utf8");
      for (const m of source.matchAll(/<button\b[\s\S]*?<\/button>/g)) {
        const tag = m[0].replace(/\s+/g, " ");
        if (tag.includes("disabled=") || tag.includes('type="submit"'))
          continue;
        if (HARMLESS.some((h) => tag.includes(h))) continue;
        const line = source.slice(0, m.index).split("\n").length;
        open.push(`${path}:${line}: ${tag.slice(0, 100)}`);
      }
    }
    expect(open, open.join("\n")).toEqual([]);
  });
});
