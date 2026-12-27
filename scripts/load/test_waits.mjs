import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

test("an idle sample, failed query and partial results are distinct", (t) => {
  const logs = mkdtempSync(join(tmpdir(), "waits-"));
  t.after(() => rmSync(logs, { recursive: true }));
  const run = (steps) => execFileSync("sh", ["-ec",
    '. ./waits.sh; DB_URL=fake; psql=query; query() { echo private >&2; return 1; }; ' +
    steps + "; report_waits"], { cwd: import.meta.dirname, env: { ...process.env, logs }, encoding: "utf8" });
  assert.match(run("sample_waits"), /1 attempted, 0 successful, 1 failed.*\nWait sampling unavailable/);
  assert.match(run("psql=true; sample_waits"), /2 attempted, 1 successful.*\nPartial.*\nSuccessful queries observed no busy/);
  const rows = run('query() { echo "Lock advisory"; }; sample_waits');
  assert.match(rows, /3 attempted, 2 successful/);
  assert.match(rows, /1 Lock advisory/);
  assert.doesNotMatch(rows, /private/);
});
