#!/usr/bin/env python3
"""No crate here may choose `ring` for TLS (SE-12, spec/post-quantum-cryptography/index.md).

`ring` has no post-quantum key exchange, and a feature that selects it removes the hybrid `X25519MLKEM768` without an
error. This reads every tracked Cargo.toml and fails on a dependency feature that selects it. `ring` for token signatures
(`jsonwebtoken`, `rusty_paseto`) is not TLS and is not looked at. It reads manifests, not what a dependency of a
dependency turns on; `deny.toml` in the service and the patient administration system covers that for `sqlx`.

`--self-test` checks the rules against manifests that must fail and pass.
"""
import pathlib
import subprocess
import sys
import tomllib

# crate -> features that select ring
FORBIDDEN = {
    "sqlx": {"tls-rustls", "tls-rustls-ring", "tls-rustls-ring-native-roots", "tls-rustls-ring-webpki", "runtime-tokio-rustls"},
    "rustls": {"ring"},
    "tokio-rustls": {"ring"},
    "quinn": {"rustls-ring"},
    "reqwest": {"rustls-tls", "rustls-tls-webpki-roots", "rustls-tls-native-roots", "__rustls-ring"},
}


def dependency_tables(manifest):
    for scope in [manifest, manifest.get("workspace", {}), *manifest.get("target", {}).values()]:
        for key in ("dependencies", "dev-dependencies", "build-dependencies"):
            yield from scope.get(key, {}).items()


def findings(text):
    found = []
    for name, spec in dependency_tables(tomllib.loads(text)):
        if not isinstance(spec, dict):
            continue
        crate = spec.get("package", name)
        for feature in sorted(FORBIDDEN.get(crate, set()) & set(spec.get("features", []))):
            found.append(f"{crate}: feature {feature!r} selects ring for TLS")
    return found


def self_test():
    bad = '[dependencies]\nsqlx = { version = "0.9", features = ["tls-rustls"] }\n'
    renamed = '[dev-dependencies]\nold = { package = "rustls", version = "0.23", features = ["ring"] }\n'
    good = '[dependencies]\nsqlx = { version = "0.9", features = ["tls-rustls-aws-lc-rs"] }\nrusty_paseto = "0.10"\n'
    assert findings(bad) and findings(renamed), "a ring feature was not found"
    assert not findings(good), "a clean manifest was refused"


def main():
    self_test()
    if sys.argv[1:] == ["--self-test"]:
        return 0
    paths = subprocess.run(["git", "ls-files", "*Cargo.toml"], capture_output=True, text=True, check=True).stdout.split()
    if not paths:
        print("no Cargo.toml found: run from the repository root", file=sys.stderr)
        return 1
    found = [f"{p}: {line}" for p in paths if not p.startswith("vendor/") for line in findings(pathlib.Path(p).read_text())]
    for line in found:
        print(line, file=sys.stderr)
    if not found:
        print(f"crypto providers ok: {len(paths)} manifests choose no ring TLS")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
