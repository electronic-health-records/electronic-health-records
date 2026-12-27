import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const parser = fileURLToPath(new URL("./memory.awk", import.meta.url));
test("both counters must be present and numeric, and no process killed", () => {
  const check = (input) => spawnSync("awk", ["-v", "container=db", "-f", parser], { input, encoding: "utf8" });
  for (const bad of ["", "\n", "0\n", "\n0\n", "0\n\n", "x\n0\n", "0\n-1\n", "0\n0x\n", "0\n0\n0\n"]) {
    const r = check(bad);
    assert.equal(r.status, 1, JSON.stringify(bad));
    assert.equal(r.stdout, "");
  }
  assert.equal(check("0\n0\n").status, 0);
  assert.match(check("1048576\n0\n").stdout, /1 MiB/);
  assert.equal(check("0\n1\n").status, 1);
});
