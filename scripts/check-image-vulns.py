#!/usr/bin/env python3
"""Check a Trivy JSON vulnerability report against release policy (PD-4).

    python3 scripts/check-image-vulns.py <trivy-report.json> [--exceptions <csv>] [--image-name <name>] [--today YYYY-MM-DD]
    python3 scripts/check-image-vulns.py --self-test

Rules:
- Fails if the report has no Results or zero package coverage (guards against silent empty scans).
- Blocks any HIGH or CRITICAL finding that has a FixedVersion (fixable).
- Blocks any finding, of any severity and excepted or not, whose CVE id is in governance/known-exploited-cves.txt (CISA's
  Known Exploited Vulnerabilities, pinned; refresh with scripts/refresh-known-exploited.py) or that the exceptions CSV
  marks kev=yes. Trivy says nothing of this itself. A finding under another kind of id only (GHSA) is matched when
  Trivy also gives the CVE id in VendorIDs.
- Fails if that list is missing, empty or not the length its header says; says how old it is when over 30 days.
- Allows unfixed HIGH/CRITICAL findings ONLY if matched by a non-expired row in governance/container-vuln-exceptions.csv
  with non-empty owner, reason, and mitigation.
"""
import csv
import datetime
import json
import pathlib
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
DEFAULT_EXCEPTIONS = ROOT / "governance" / "container-vuln-exceptions.csv"
DEFAULT_KEV = ROOT / "governance" / "known-exploited-cves.txt"
STALE_AFTER_DAYS = 30
BLOCK_SEVERITIES = {"HIGH", "CRITICAL"}
REQUIRED_COLS = {"id", "cve", "package", "installed_version", "severity", "fixable", "kev", "image_scope", "reason", "owner", "mitigation", "expiry"}


def load_exceptions(path: pathlib.Path) -> tuple[list[dict], list[str]]:
    errors = []
    if not path.exists():
        return [], [f"exceptions file missing: {path}"]
    with path.open(encoding="utf-8", newline="") as fh:
        reader = csv.DictReader(fh)
        if not reader.fieldnames or not REQUIRED_COLS.issubset(set(reader.fieldnames)):
            return [], [f"{path}: missing columns {sorted(REQUIRED_COLS - set(reader.fieldnames or []))}"]
        rows = list(reader)
    for row in rows:
        for col in ("id", "cve", "package", "owner", "reason", "mitigation", "expiry"):
            if not (row.get(col) or "").strip():
                errors.append(f"{path}: row {row.get('id', '?')} missing '{col}'")
        try:
            datetime.date.fromisoformat(row["expiry"].strip())
        except ValueError:
            errors.append(f"{path}: row {row.get('id', '?')} has invalid expiry '{row.get('expiry')}'")
    return rows, errors


def load_known_exploited(path: pathlib.Path) -> tuple[set[str], datetime.date | None, list[str]]:
    if not path.exists():
        return set(), None, [f"known exploited list missing: {path}"]
    header, ids = {}, []
    for line in path.read_text(encoding="utf-8").splitlines():
        if line.startswith("#"):
            key, _, value = line[1:].partition(":")
            header[key.strip()] = value.strip()
        elif line.strip():
            ids.append(line.strip())
    errors = []
    if not ids or header.get("count") != str(len(ids)) or not all(i.startswith("CVE-") for i in ids):
        errors.append(f"{path}: holds {len(ids)} ids and says {header.get('count')}: refresh it")
    try:
        fetched = datetime.date.fromisoformat(header.get("fetched", ""))
    except ValueError:
        fetched = None
        errors.append(f"{path}: no '# fetched:' date")
    return set(ids), fetched, errors


def match_exception(vuln: dict, exceptions: list[dict], image_name: str, today: datetime.date) -> tuple[dict | None, str | None]:
    cve = vuln.get("VulnerabilityID", "")
    pkg = vuln.get("PkgName", "")
    for row in exceptions:
        if row.get("cve", "").strip() != cve or row.get("package", "").strip() != pkg:
            continue
        scope = [s.strip() for s in row.get("image_scope", "").split(";") if s.strip()]
        if image_name and scope and image_name not in scope and "*" not in scope:
            continue
        expiry = datetime.date.fromisoformat(row["expiry"].strip())
        if expiry < today:
            return row, f"expired on {expiry.isoformat()}"
        return row, None
    return None, None


def evaluate(
    report: dict, exceptions: list[dict], image_name: str, today: datetime.date, known_exploited: set[str]
) -> tuple[list[str], str]:
    problems = []
    results = report.get("Results") or []
    if not results:
        return ["Trivy report has zero Results (no scanner coverage)"], "0 results"

    total_pkgs = 0
    total_vulns = 0
    excepted = 0
    for res in results:
        pkgs = res.get("Packages") or []
        vulns = res.get("Vulnerabilities") or []
        total_pkgs += len(pkgs)
        total_vulns += len(vulns)
        for v in vulns:
            sev = str(v.get("Severity", "")).upper()
            cve = v.get("VulnerabilityID", "unknown")
            pkg = v.get("PkgName", "unknown")
            installed = v.get("InstalledVersion", "")
            fixed = str(v.get("FixedVersion", "")).strip()
            exc, exc_err = match_exception(v, exceptions, image_name, today)
            listed = not known_exploited.isdisjoint([cve, *(v.get("VendorIDs") or [])])
            if listed or (exc is not None and exc.get("kev", "").strip().lower() == "yes"):
                problems.append(f"KEV {sev} {cve} in {pkg}@{installed}")
            elif sev not in BLOCK_SEVERITIES:
                continue
            elif fixed:
                problems.append(f"fixable {sev} {cve} in {pkg}@{installed} (fixed in {fixed})")
            elif exc is None:
                problems.append(f"unexcepted unfixed {sev} {cve} in {pkg}@{installed}")
            elif exc_err:
                problems.append(f"exception {exc.get('id')} for {cve} in {pkg} {exc_err}")
            else:
                excepted += 1

    if total_pkgs == 0:
        problems.append("Trivy report scanned 0 packages (coverage check failed; run trivy with --list-all-pkgs)")

    summary = f"{len(results)} targets, {total_pkgs} packages scanned, {total_vulns} vulnerabilities ({excepted} excepted)"
    return problems, summary


def self_test() -> int:
    today = datetime.date(2026, 12, 26)
    exc_row = {
        "id": "CV-01",
        "cve": "CVE-2026-1",
        "package": "libc6",
        "installed_version": "2.41",
        "severity": "HIGH",
        "fixable": "no",
        "kev": "no",
        "image_scope": "svc",
        "reason": "upstream unfixed",
        "owner": "maintainer",
        "mitigation": "utf8 only",
        "expiry": "2027-06-25",
    }
    clean = {"Results": [{"Target": "os", "Packages": [{"Name": "libc6"}], "Vulnerabilities": [{"VulnerabilityID": "CVE-2026-1", "PkgName": "libc6", "InstalledVersion": "2.41", "Severity": "HIGH"}]}]}
    probs, _ = evaluate(clean, [exc_row], "svc", today, set())
    assert probs == [], f"expected excepted unfixed HIGH to pass, got {probs}"

    # Known exploited: any severity, excepted or not, by either id.
    probs, _ = evaluate(clean, [exc_row], "svc", today, {"CVE-2026-1"})
    assert any(p.startswith("KEV HIGH") for p in probs), f"expected an excepted known exploited HIGH to fail, got {probs}"
    for severity in ("MEDIUM", "LOW", "UNKNOWN"):
        minor = {"Results": [{"Target": "os", "Packages": [{"Name": "libc6"}], "Vulnerabilities": [{"VulnerabilityID": "CVE-2026-2", "PkgName": "libc6", "InstalledVersion": "2.41", "Severity": severity}]}]}
        probs, _ = evaluate(minor, [], "svc", today, {"CVE-2026-2"})
        assert probs == [f"KEV {severity} CVE-2026-2 in libc6@2.41"], f"expected known exploited {severity} to fail, got {probs}"
        probs, _ = evaluate(minor, [], "svc", today, {"CVE-2026-3"})
        assert probs == [], f"expected an unlisted {severity} to pass, got {probs}"
    other = {"Results": [{"Target": "os", "Packages": [{"Name": "p"}], "Vulnerabilities": [{"VulnerabilityID": "GHSA-x", "VendorIDs": ["CVE-2026-2"], "PkgName": "p", "Severity": "LOW"}]}]}
    probs, _ = evaluate(other, [], "svc", today, {"CVE-2026-2"})
    assert any(p.startswith("KEV LOW GHSA-x") for p in probs), f"expected a match by VendorIDs, got {probs}"

    listed, fetched, errs = load_known_exploited(DEFAULT_KEV)
    assert not errs and fetched and "CVE-2021-44228" in listed, f"the committed list does not load: {errs}"

    fixable = {"Results": [{"Target": "os", "Packages": [{"Name": "libc6"}], "Vulnerabilities": [{"VulnerabilityID": "CVE-2026-1", "PkgName": "libc6", "InstalledVersion": "2.41", "FixedVersion": "2.42", "Severity": "HIGH"}]}]}
    probs, _ = evaluate(fixable, [exc_row], "svc", today, set())
    assert any("fixable" in p for p in probs), f"expected fixable HIGH to fail, got {probs}"

    expired = dict(exc_row, expiry="2026-01-01")
    probs, _ = evaluate(clean, [expired], "svc", today, set())
    assert any("expired" in p for p in probs), f"expected expired exception to fail, got {probs}"

    empty = {"Results": [{"Target": "os", "Packages": [], "Vulnerabilities": []}]}
    probs, _ = evaluate(empty, [], "svc", today, set())
    assert any("0 packages" in p for p in probs), f"expected zero package coverage to fail, got {probs}"

    with tempfile.TemporaryDirectory() as td:
        p = pathlib.Path(td) / "exc.csv"
        p.write_text("id,cve,package,installed_version,severity,fixable,kev,image_scope,reason,owner,mitigation,expiry\nCV-1,CVE-1,libc6,1,HIGH,no,no,*,r,o,m,not-a-date\n", encoding="utf-8")
        _, errs = load_exceptions(p)
        assert errs, "expected invalid expiry date to fail"

        short = pathlib.Path(td) / "kev.txt"
        short.write_text("# fetched: 2026-12-26\n# count: 2\nCVE-2026-1\n", encoding="utf-8")
        assert load_known_exploited(short)[2], "expected a cut-off list to fail"
        assert load_known_exploited(pathlib.Path(td) / "absent.txt")[2], "expected a missing list to fail"

    print("check-image-vulns: self-test passed")
    return 0


def main(argv: list[str]) -> int:
    if argv == ["--self-test"]:
        return self_test()
    if not argv:
        print("usage: check-image-vulns.py <trivy-report.json> [--exceptions <csv>] [--image-name <name>] [--today YYYY-MM-DD]", file=sys.stderr)
        return 2
    report_path = pathlib.Path(argv[0])
    exc_path = DEFAULT_EXCEPTIONS
    image_name = ""
    today = datetime.date.today()
    i = 1
    while i < len(argv):
        if argv[i] == "--exceptions" and i + 1 < len(argv):
            exc_path = pathlib.Path(argv[i + 1])
            i += 2
        elif argv[i] == "--image-name" and i + 1 < len(argv):
            image_name = argv[i + 1]
            i += 2
        elif argv[i] == "--today" and i + 1 < len(argv):
            today = datetime.date.fromisoformat(argv[i + 1])
            i += 2
        else:
            print(f"check-image-vulns: unknown argument '{argv[i]}'", file=sys.stderr)
            return 2

    exceptions, exc_errors = load_exceptions(exc_path)
    known_exploited, fetched, kev_errors = load_known_exploited(DEFAULT_KEV)
    exc_errors += kev_errors
    if fetched and (today - fetched).days > STALE_AFTER_DAYS:
        print(
            f"check-image-vulns: the known exploited list is {(today - fetched).days} days old; "
            "run python3 scripts/refresh-known-exploited.py",
            file=sys.stderr,
        )
    if exc_errors:
        for e in exc_errors:
            print(f"check-image-vulns: {e}", file=sys.stderr)
        return 1
    report = json.loads(report_path.read_text(encoding="utf-8"))
    problems, summary = evaluate(report, exceptions, image_name, today, known_exploited)
    print(f"check-image-vulns: {summary}")
    for p in problems:
        print(f"check-image-vulns: BLOCK {p}", file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
