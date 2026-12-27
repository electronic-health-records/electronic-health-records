"""Run the current chart regression tests against two trusted local revisions."""
import argparse
import shutil
import subprocess
import tarfile
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
UI = Path("electronic-health-record-ui-with-svelte")
TEST = Path("tests/unit/patient-page.test.ts")


def compare(revision):
    commit = subprocess.check_output(
        ["git", "rev-parse", "--verify", "--end-of-options", revision + "^{commit}"],
        cwd=ROOT, text=True,
    ).strip()
    print(f"Testing chart at {commit}", flush=True)
    with tempfile.TemporaryDirectory(prefix="chart-comparison-") as temp:
        dest = Path(temp)
        archive = dest / "ui.tar"
        subprocess.run(
            ["git", "archive", "--output", archive, commit, "--", UI],
            cwd=ROOT, check=True,
        )
        with tarfile.open(archive) as source:
            source.extractall(dest, filter="data")
        (dest / UI / "node_modules").symlink_to(ROOT / UI / "node_modules", target_is_directory=True)
        shutil.copyfile(ROOT / UI / TEST, dest / UI / TEST)
        fixture = Path("scripts/load/chart-open.json")
        (dest / fixture).parent.mkdir(parents=True)
        shutil.copyfile(ROOT / fixture, dest / fixture)
        run = subprocess.run(["pnpm", "exec", "vitest", "run", TEST, "--reporter=verbose"],
                             cwd=dest / UI)
        return run.returncode == 0


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("before")
    parser.add_argument("after")
    args = parser.parse_args()
    results = [compare(revision) for revision in (args.before, args.after)]
    return 0 if all(results) else 1


if __name__ == "__main__":
    raise SystemExit(main())
