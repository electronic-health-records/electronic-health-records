// @vitest-environment node
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

// AD-51, H-115: a field with neither `id` nor `name` cannot be found again after an idle sign-out, so what was
// typed or ticked in it cannot be put back.
const SRC = join(__dirname, "../../src");

/** Every opening tag of a form field, whole: a `>` inside braces or quotes does not end it. */
function fields(source: string): { line: number; tag: string }[] {
  const found: { line: number; tag: string }[] = [];
  for (const match of source.matchAll(/<(input|select|textarea)(?=[\s/>])/g)) {
    let depth = 0;
    let quote = "";
    let end = match.index + match[0].length;
    for (; end < source.length; end++) {
      const c = source[end]!;
      if (quote) {
        if (c === quote) quote = "";
      } else if (c === '"' || c === "'" || c === "`") quote = c;
      else if (c === "{") depth++;
      else if (c === "}") depth--;
      else if (c === ">" && depth === 0) break;
    }
    found.push({
      line: source.slice(0, match.index).split("\n").length,
      tag: source.slice(match.index, end + 1),
    });
  }
  return found;
}

describe("every field a person can fill can be found again (AD-51)", () => {
  const files = readdirSync(SRC, { recursive: true, encoding: "utf8" })
    .filter((f) => f.endsWith(".svelte"))
    // The layout's own picker is in the header, outside `<main>`, where no draft is taken.
    .filter((f) => f !== "routes/+layout.svelte");

  it("has an id or a name on each", () => {
    let count = 0;
    const without: string[] = [];
    for (const file of files) {
      for (const { line, tag } of fields(
        readFileSync(join(SRC, file), "utf8"),
      )) {
        count++;
        if (!/[\s{](id|name)\s*[=}]/.test(tag)) without.push(`${file}:${line}`);
      }
    }
    expect(count).toBeGreaterThan(200);
    expect(without).toEqual([]);
  });
});
