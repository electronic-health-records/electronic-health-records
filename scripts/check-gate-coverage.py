#!/usr/bin/env python3
"""Every crate, package, app, test target and fuzz directory is run by some gate CI calls (EH-26).

`check-gates.py` proves that each gate script is called. It cannot tell that a crate was never put in one. This
runs each formatting, lint, test and build gate that ci.yml names, in an empty copy of the tree where cargo, pnpm,
swift, gradle and the rest only write down where they were run and with what, and then asks of every manifest
whether anything did.

Nothing is built: a gate's loops and `cd`s run for real, and its tools do not.

What each thing needs:
  crate (Cargo.toml with [package])  fmt, lint (all targets), test (integration tests too), msrv if it names one
  fuzz crate                         build (`cargo check`, or clippy)
  [[test]] with required-features    a test run that turns them on
  package.json                       lint, check, test
  Package.swift                      test
  Gradle project (settings file)     test, build

A thing that is not run is listed, with its reason, in scripts/gate-coverage-exceptions.tsv
(`path<TAB>what<TAB>reason`). An exception that is no longer needed fails too.

usage: check-gate-coverage.py [ROOT]     exit 0 when everything is covered or excepted, 1 otherwise, 2 if a gate
                                         could not be read
"""

import glob
import os
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib

# A gate is read when its name says it formats, lints, checks, tests or builds. Anything else (a container, a drill,
# a document check) covers nothing here, so leaving it out can only report too much, never too little.
READ = re.compile(r"(-(fmt|clippy|clippy-arithmetic|test|tests|lint|check|unit|static|build)|^rust-msrv)$")
NOT_READ = {
    "scratch-db-test": "tests a shell script; runs no crate or package",
}
# Setup that a gate calls and that would reach the network: replaced by a script that does nothing.
SETUP = ("scripts/fetch-lily.sh",)
TOOLS = ("cargo", "rustup", "pnpm", "swift", "xcodebuild", "python3", "git", "curl", "podman", "node")
STUB = """#!/bin/sh
{
  printf '%s\\t%s' "$(basename "$0")" "$(pwd -P)"
  for a in "$@"; do printf '\\t%s' "$a"; done
  printf '\\n'
} >>"$GATE_LOG"
"""
SKIP_DIRS = {".git", "target", "node_modules", ".build", ".svelte-kit"}


def tracked(root):
    """The repository's files: git's list (with those not yet added), or (for a test's fixture) what is there."""
    if os.path.isdir(os.path.join(root, ".git")) or os.path.isfile(os.path.join(root, ".git")):
        out = subprocess.run(["git", "-C", root, "ls-files", "-z", "--cached", "--others", "--exclude-standard"], capture_output=True, check=True).stdout
        return [p for p in out.decode().split("\0") if p]
    found = []
    for base, dirs, files in os.walk(root):
        dirs[:] = [d for d in dirs if d not in SKIP_DIRS]
        found += [os.path.relpath(os.path.join(base, f), root) for f in files]
    return found


def ci_gates(root):
    with open(os.path.join(root, ".github", "workflows", "ci.yml"), encoding="utf-8") as handle:
        lines = [line for line in handle if not line.lstrip().startswith("#")]
    return sorted(set(re.findall(r"sh scripts/gates/([\w.-]+)\.sh", "".join(lines))))


def skeleton(root, files, into):
    """The directories, the scripts, the manifests the gates read, and a recorder where a Gradle wrapper was."""
    for path in files:
        os.makedirs(os.path.join(into, os.path.dirname(path)), exist_ok=True)
        name = os.path.basename(path)
        copy = "scripts/" in "/" + path or name in ("Cargo.toml", "gradle-wrapper.properties")
        if copy and os.path.isfile(os.path.join(root, path)):
            shutil.copy(os.path.join(root, path), os.path.join(into, path))
        if name == "gradlew":
            stub = os.path.join(into, path)
            with open(stub, "w", encoding="utf-8") as handle:
                handle.write(STUB)
            os.chmod(stub, 0o755)
    for path in SETUP:
        if os.path.isfile(os.path.join(into, path)):
            with open(os.path.join(into, path), "w", encoding="utf-8") as handle:
                handle.write("#!/bin/sh\n")


def run_gates(root, files):
    """What every read gate would run: a list of (gate, tool, directory, arguments)."""
    ran, broken = [], []
    with tempfile.TemporaryDirectory() as temp:
        temp = os.path.realpath(temp)
        tree, bin_dir, log = os.path.join(temp, "tree"), os.path.join(temp, "bin"), os.path.join(temp, "log")
        os.makedirs(tree)
        os.makedirs(bin_dir)
        skeleton(root, files, tree)
        for tool in TOOLS:
            with open(os.path.join(bin_dir, tool), "w", encoding="utf-8") as handle:
                handle.write(STUB)
            os.chmod(os.path.join(bin_dir, tool), 0o755)
        env = {"PATH": f"{bin_dir}:/usr/bin:/bin", "HOME": temp, "GATE_LOG": log}
        for gate in ci_gates(root):
            if not READ.search(gate) or gate in NOT_READ:
                continue
            open(log, "w", encoding="utf-8").close()
            done = subprocess.run(["/bin/sh", os.path.join(tree, "scripts", "gates", gate + ".sh")], cwd=tree,
                                  env=env, capture_output=True, text=True, timeout=120)
            if done.returncode != 0:
                broken.append(f"{gate}: exit {done.returncode}: {(done.stderr or done.stdout).strip()[-300:]}")
            with open(log, encoding="utf-8") as handle:
                for line in handle:
                    tool, directory, *args = line.rstrip("\n").split("\t")
                    ran.append((gate, tool, os.path.relpath(directory, tree), args))
    return ran, broken


def load(root, path):
    with open(os.path.join(root, path), "rb") as handle:
        return tomllib.load(handle)


def inside(path, parent):
    return parent == "." or path == parent or path.startswith(parent + "/")


def crates_of(root, files):
    """Every manifest by its directory."""
    return {os.path.dirname(f) or ".": load(root, f) for f in files if os.path.basename(f) == "Cargo.toml"}


def members(root, crates, top):
    """The packages of the workspace whose root is `top`: itself, the members it names, and their path
    dependencies under it, as cargo counts them."""
    space = crates[top].get("workspace", {})

    def expand(patterns):
        found = set()
        for pattern in patterns:
            for hit in glob.glob(os.path.join(root, top, pattern)):
                found.add(os.path.normpath(os.path.relpath(hit, root)))
        return found

    excluded = expand(space.get("exclude", []))
    found = {d for d in expand(space.get("members", [])) if d in crates}
    if "package" in crates[top]:
        found.add(top)
    queue = list(found)
    while queue:
        at = queue.pop()
        for table in ("dependencies", "dev-dependencies", "build-dependencies"):
            for dependency in crates[at].get(table, {}).values():
                if isinstance(dependency, dict) and "path" in dependency:
                    target = os.path.normpath(os.path.join(at, dependency["path"]))
                    if (target in crates and target not in found and inside(target, top)
                            and target not in excluded and "workspace" not in crates[target]):
                        found.add(target)
                        queue.append(target)
    return found - excluded


def scope(root, crates, directory, args):
    """The packages a cargo command run in `directory` with `args` works on."""
    if "--manifest-path" in args:
        directory = os.path.normpath(os.path.join(directory, os.path.dirname(args[args.index("--manifest-path") + 1])
                                                  or "."))
    at = directory
    while at not in crates and at != ".":
        at = os.path.dirname(at) or "."
    if at not in crates:
        return set()
    tops = [d for d in crates if "workspace" in crates[d] and at in members(root, crates, d) | {d}]
    top = max(tops, key=len) if tops else at
    every = members(root, crates, top) if "workspace" in crates[top] else {at}
    if "--workspace" in args or "--all" in args:
        return every
    for flag in ("-p", "--package"):
        if flag in args:
            name = args[args.index(flag) + 1]
            return {d for d in every if crates[d].get("package", {}).get("name") == name}
    if "package" in crates[at]:
        return {at}
    return every


def features(args):
    named = set()
    for i, arg in enumerate(args):
        if arg == "--features":
            named |= set(re.split(r"[ ,]+", args[i + 1]))
        elif arg.startswith("--features="):
            named |= set(re.split(r"[ ,]+", arg.split("=", 1)[1]))
    return named


def cargo_coverage(root, crates, ran):
    covered, tests = {}, {}
    for _gate, tool, directory, args in ran:
        msrv = False
        if tool == "rustup" and args[:1] == ["run"] and args[2:3] == ["cargo"]:
            msrv, args = True, args[3:]
        elif tool != "cargo":
            continue
        args = [a for a in args if not a.startswith("+")]
        if not args:
            continue
        command, rest = args[0], args[1:]
        rest = rest[:rest.index("--")] if "--" in rest and command != "fmt" else rest
        narrowed = any(a in rest for a in ("--lib", "--bins", "--bin", "--test", "--doc", "--example", "--bench"))
        kinds = []
        if msrv:
            kinds = ["msrv"]
        elif command == "fmt" and "--check" in args:
            kinds = ["fmt"]
        elif command == "clippy":
            kinds = ["build"] + (["lint"] if "--all-targets" in rest else [])
        elif command in ("check", "build"):
            kinds = ["build"]
        elif command in ("test", "nextest", "llvm-cov"):
            if not narrowed or "--tests" in rest or "--all-targets" in rest:
                kinds = ["test"]
        for package in scope(root, crates, directory, args):
            covered.setdefault(package, set()).update(kinds)
            if "test" in kinds:
                tests.setdefault(package, []).append("*" if "--all-features" in rest else features(rest))
    return covered, tests


def required(root, files, ran):
    """(path, what) for everything that should be run, and those of them that are."""
    crates = crates_of(root, files)
    covered, tests = cargo_coverage(root, crates, ran)
    need, have = set(), set()
    for directory, manifest in crates.items():
        if "package" not in manifest:
            continue
        package = manifest["package"]
        fuzz = package.get("metadata", {}).get("cargo-fuzz") or os.path.basename(directory) == "fuzz"
        kinds = ["build"] if fuzz else ["fmt", "lint", "test"] + (["msrv"] if "rust-version" in package else [])
        for kind in kinds:
            need.add((directory, kind))
            if kind in covered.get(directory, set()):
                have.add((directory, kind))
        default = set(manifest.get("features", {}).get("default", []))
        for target in manifest.get("test", []):
            wanted = set(target.get("required-features", []))
            if not wanted and target.get("test", True):
                continue
            item = (directory, "test:" + target.get("name", "?"))
            need.add(item)
            if target.get("test", True) and any(
                    on == "*" or wanted <= (on | default) for on in tests.get(directory, [])):
                have.add(item)

    scripts = {"lint": "lint", "check": "check", "check:tests": "check", "test": "test", "test:unit": "test"}
    for path in files:
        directory, name = os.path.dirname(path) or ".", os.path.basename(path)
        if name == "package.json" and "node_modules" not in path:
            kinds = ("lint", "check", "test")
        elif name == "Package.swift":
            kinds = ("test",)
        elif name in ("settings.gradle.kts", "settings.gradle"):
            kinds = ("test", "build")
        else:
            continue
        need.update((directory, kind) for kind in kinds)
        for _gate, tool, at, args in ran:
            if at != directory:
                continue
            if name == "package.json" and tool == "pnpm" and args:
                word = args[1] if args[0] == "run" and len(args) > 1 else args[0]
                if args[:2] == ["exec", "vitest"]:
                    word = "test"
                if word in scripts:
                    have.add((directory, scripts[word]))
            elif name == "Package.swift" and tool == "swift" and args[:1] == ["test"]:
                have.add((directory, "test"))
            elif tool == "gradlew":
                tasks = [a.rsplit(":", 1)[-1] for a in args if not a.startswith("-")]
                if any(t.startswith("test") for t in tasks):
                    have.add((directory, "test"))
                if any(t.startswith(("assemble", "build", "bundle")) for t in tasks):
                    have.add((directory, "build"))
    return need, have


def exceptions(root):
    path = os.path.join(root, "scripts", "gate-coverage-exceptions.tsv")
    found, bad = {}, []
    if not os.path.isfile(path):
        return found, bad
    with open(path, encoding="utf-8") as handle:
        for number, line in enumerate(handle, 1):
            line = line.rstrip("\n")
            if not line.strip() or line.startswith("#"):
                continue
            parts = line.split("\t")
            if len(parts) != 3 or not all(p.strip() for p in parts):
                bad.append(f"exceptions line {number}: a path, what is not run and why, separated by tabs")
                continue
            found[(parts[0], parts[1])] = parts[2]
    return found, bad


def main(argv):
    root = os.path.abspath(argv[1] if len(argv) > 1 else os.path.join(os.path.dirname(__file__), ".."))
    files = tracked(root)
    ran, broken = run_gates(root, files)
    if broken or not ran:
        for line in broken or ["no gate ran anything"]:
            print(f"gate coverage: could not read a gate: {line}", file=sys.stderr)
        return 2
    need, have = required(root, files, ran)
    excepted, problems = exceptions(root)
    for directory, what in sorted(need - have - set(excepted)):
        problems.append(f"{directory}: no gate that CI calls does `{what}`")
    for item in sorted(set(excepted)):
        if item not in need:
            problems.append(f"{item[0]} `{item[1]}`: excepted, but there is no such thing to run")
        elif item in have:
            problems.append(f"{item[0]} `{item[1]}`: excepted, but a gate does run it: remove the exception")
    for line in problems:
        print(f"gate coverage: {line}", file=sys.stderr)
    if problems:
        print(f"gate coverage: {len(problems)} problem(s)", file=sys.stderr)
        return 1
    places = len({d for d, _ in need})
    print(f"gate coverage: {places} manifests, {len(need)} things to run, {len(set(excepted))} excepted by name")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
