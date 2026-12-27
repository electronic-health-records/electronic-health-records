"""Maintain the standalone rule libraries without a shared runtime dependency."""
import argparse
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
MODULES = ROOT / "modules"
LAB = MODULES / "laboratory"
SOURCE = LAB / "laboratory-results-with-rust"
BLANK = MODULES / "pharmacy/pharmacy-safety-with-rust/src/blank.rs"


def inventory():
    rows = (ROOT / "scripts/rule-modules.tsv").read_text().splitlines()
    crates = {}
    for line in rows:
        crate, variant = line.split("\t")
        if crate in crates or variant not in ("original", "shared", "none"):
            raise ValueError(line)
        crates[crate] = variant
    gates = ROOT / "scripts/gates"
    coverage = (gates / "coverage-modules.sh").read_text().splitlines()
    msrv = (gates / "rust-msrv.sh").read_text().split()
    for crate in crates:
        if not (MODULES / crate / "Cargo.toml").is_file():
            raise ValueError(f"Missing crate {crate}")
        if "modules/" + crate not in msrv or not any(line.endswith(" " + crate) for line in coverage):
            raise ValueError(f"Missing MSRV or coverage gate for {crate}")
    return crates


def shared_files(crates):
    original = BLANK.read_text()
    shared = original.replace(
        "The pharmacy, nutrition, histology, haematology and vaccinations modules",
        "Other modules, pharmacy among them,",
    )
    for crate, variant in crates.items():
        folder = MODULES / crate
        for name in ("clippy.toml", "deny.toml"):
            yield folder / name, (SOURCE / name).read_bytes()
        for name in ("rust-toolchain.toml", "scripts/check-hazard-log.py"):
            yield folder.parent / name, (LAB / name).read_bytes()
        blank = folder / "src/blank.rs"
        if variant == "none":
            if blank.exists():
                raise ValueError(f"Unregistered validator {blank}")
        else:
            yield blank, (original if variant == "original" else shared).encode()


def sync(files, write):
    different = []
    for path, expected in files:
        if not path.exists() or path.read_bytes() != expected:
            different.append(path)
            if write:
                path.write_bytes(expected)
    return different


if __name__ == "__main__":
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument("--write", action="store_true")
    write = args.parse_args().write
    crates = inventory()
    changed = sync(shared_files(crates), write)
    for path in changed:
        print(path.relative_to(ROOT))
    if changed and not write:
        raise SystemExit("Shared rule files differ. Review before running with --write.")
    print(f"Checked {len(crates)} rule libraries")
