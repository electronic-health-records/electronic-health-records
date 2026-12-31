import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

const DIR = join(process.cwd(), "tests", "e2e-keycloak");

describe("the browser tests against a real stack", () => {
  it("answer nothing for the API", () => {
    const files = readdirSync(DIR).filter((f) => f.endsWith(".ts"));
    expect(files).not.toEqual([]);
    for (const file of files) {
      const text = readFileSync(join(DIR, file), "utf8");
      // The stubs of the other browser tests would hide the real API (the nightly run of 31 December).
      expect(text, file).not.toMatch(
        /from "\.\.\/e2e\/(fixtures|default-stubs)"/,
      );
    }
  });
});
