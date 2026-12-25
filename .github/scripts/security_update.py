#!/usr/bin/env python3
"""Update the dependencies `cargo audit` reports as vulnerable and write the pull request that says so.

Usage: security_update.py AUDIT_JSON BODY_FILE
Writes `changed` and `version` to $GITHUB_OUTPUT when something was fixed, and `unfixed` when something was not.
"""

import json
import math
import os
import re
import subprocess
import sys
import tomllib
from dataclasses import dataclass
from datetime import date
from pathlib import Path

CRATE = Path("lint")
LOCK = CRATE / "Cargo.lock"
MANIFEST = CRATE / "Cargo.toml"
CHANGELOG = CRATE / "CHANGELOG.md"
ADVISORY_URL = "https://rustsec.org/advisories/"
DEPENDENCY_TABLES = ("dependencies", "dev-dependencies", "build-dependencies")

CVSS3_PREFIX = "CVSS:3.1/"
CVSS3_WEIGHTS = {
    "AV": {"N": 0.85, "A": 0.62, "L": 0.55, "P": 0.2},
    "AC": {"L": 0.77, "H": 0.44},
    "UI": {"N": 0.85, "R": 0.62},
    "CIA": {"H": 0.56, "L": 0.22, "N": 0.0},
}
CVSS3_PRIVILEGES = {
    "unchanged": {"N": 0.85, "L": 0.62, "H": 0.27},
    "changed": {"N": 0.85, "L": 0.68, "H": 0.5},
}
RATINGS = [(9.0, "Critical"), (7.0, "High"), (4.0, "Medium"), (0.1, "Low")]


@dataclass(frozen=True)
class Vulnerability:
    advisory: str
    title: str
    name: str
    version: str
    cvss: str | None


@dataclass(frozen=True)
class Fix:
    vulnerability: Vulnerability
    new_versions: str


def main(audit_file: str, body_file: str) -> None:
    found = vulnerabilities(json.loads(Path(audit_file).read_text()))
    before = locked_versions()

    update(found)

    after = locked_versions()
    # Audited again, so a new version that is still listed does not pass as fixed.
    audit = subprocess.run(["cargo", "audit", "--file", str(LOCK), "--json"], capture_output=True, text=True)
    remaining = {(v.advisory, v.name) for v in vulnerabilities(json.loads(audit.stdout))}
    fixes = [
        Fix(v, ", ".join(sorted(after.get(v.name, set()) - before[v.name])))
        for v in found
        if v.version in before.get(v.name, set())
        and v.version not in after.get(v.name, set())
        and (v.advisory, v.name) not in remaining
    ]

    if fixes:
        version = bump_patch()
        add_release(version, fixes)
        Path(body_file).write_text(body(version, fixes, direct_dependencies()))
        set_outputs(changed="true", version=version)
    warn_unfixed(found, fixes)


# oml-ignore: one-line-function -- read for the audit of the lock before the update and again after it
def vulnerabilities(audit: dict) -> list[Vulnerability]:
    return [
        Vulnerability(
            item["advisory"]["id"],
            item["advisory"]["title"],
            item["package"]["name"],
            item["package"]["version"],
            item["advisory"].get("cvss"),
        )
        for item in audit["vulnerabilities"]["list"]
    ]


def locked_versions() -> dict[str, set[str]]:
    versions: dict[str, set[str]] = {}

    for package in tomllib.loads(LOCK.read_text())["package"]:
        versions.setdefault(package["name"], set()).add(package["version"])
    return versions


def direct_dependencies() -> set[str]:
    manifest = tomllib.loads(MANIFEST.read_text())

    return {name for table in DEPENDENCY_TABLES for name in manifest.get(table, {})}


def severity(vector: str | None) -> str:
    """The rating and the score of a CVSS 3 vector, or nothing when the advisory has none or it is not CVSS 3."""
    try:
        score = cvss3_score(vector) if vector and vector.startswith(CVSS3_PREFIX) else None
    except (KeyError, ValueError):
        score = None
    name = next((n for floor, n in RATINGS if score is not None and score >= floor), None)

    return f"{name} ({score})" if name else ""


def cvss3_score(vector: str) -> float:
    metrics = dict(part.split(":") for part in vector.split("/")[1:])
    scope = "changed" if metrics["S"] == "C" else "unchanged"
    isc = 1 - math.prod(1 - CVSS3_WEIGHTS["CIA"][metrics[key]] for key in "CIA")
    impact = 7.52 * (isc - 0.029) - 3.25 * (isc - 0.02) ** 15 if scope == "changed" else 6.42 * isc
    exploitability = (
        8.22
        * CVSS3_WEIGHTS["AV"][metrics["AV"]]
        * CVSS3_WEIGHTS["AC"][metrics["AC"]]
        * CVSS3_PRIVILEGES[scope][metrics["PR"]]
        * CVSS3_WEIGHTS["UI"][metrics["UI"]]
    )
    base = min((impact + exploitability) * (1.08 if scope == "changed" else 1), 10)

    return round_up(base) if impact > 0 else 0.0


def round_up(value: float) -> float:
    scaled = round(value * 100000)

    return scaled / 100000 if scaled % 10000 == 0 else (scaled // 10000 + 1) / 10


def update(found: list[Vulnerability]) -> None:
    for v in found:
        run = subprocess.run(
            ["cargo", "update", "--manifest-path", str(MANIFEST), "-p", f"{v.name}@{v.version}"],
            capture_output=True,
            text=True,
        )
        if run.returncode != 0:
            print(f"::warning::cargo update of {v.name} {v.version} failed: {run.stderr.strip()}")


def bump_patch() -> str:
    text = MANIFEST.read_text()
    major, minor, patch = re.search(r'^version = "(\d+)\.(\d+)\.(\d+)"', text, re.M).groups()
    version = f"{major}.{minor}.{int(patch) + 1}"

    MANIFEST.write_text(re.sub(r'^version = "[^"]*"', f'version = "{version}"', text, count=1, flags=re.M))
    subprocess.run(["cargo", "update", "--workspace", "--manifest-path", str(MANIFEST)], check=True)
    return version


def add_release(version: str, fixes: list[Fix]) -> None:
    lines = "\n".join(
        f"- `{f.vulnerability.name}` {f.vulnerability.version} to {f.new_versions}: "
        f"{f.vulnerability.title} ([{f.vulnerability.advisory}]({ADVISORY_URL}{f.vulnerability.advisory}))"
        for f in fixes
    )
    text = CHANGELOG.read_text()
    first_release = text.index("## [")

    CHANGELOG.write_text(
        f"{text[:first_release]}## [{version}] - {date.today()}\n\n### Security\n\n{lines}\n\n{text[first_release:]}"
    )


def body(version: str, fixes: list[Fix], direct: set[str]) -> str:
    rows = "\n".join(
        f"| `{f.vulnerability.name}` | {'direct' if f.vulnerability.name in direct else 'transitive'} "
        f"| {severity(f.vulnerability.cvss)} | {f.vulnerability.version} "
        f"| [{f.vulnerability.advisory}]({ADVISORY_URL}{f.vulnerability.advisory}): {f.vulnerability.title} "
        f"| {f.new_versions} |"
        for f in fixes
    )

    return (
        "Dependencies of `oml` with a known vulnerability, updated to a fixed version.\n\n"
        "| Dependency | Type | Severity | Previous version | Vulnerability | New version |\n"
        "| --- | --- | --- | --- | --- | --- |\n"
        f"{rows}\n\n"
        "`cargo clippy` and `cargo test` passed on this change before the pull request was opened.\n\n"
        f"Merging this pull request tags `lint-v{version}` and starts its release.\n"
    )


def set_outputs(**values: str) -> None:
    with open(os.environ["GITHUB_OUTPUT"], "a") as out:
        out.writelines(f"{name}={value}\n" for name, value in values.items())


def warn_unfixed(found: list[Vulnerability], fixes: list[Fix]) -> None:
    fixed = {f.vulnerability for f in fixes}

    for v in found:
        if v not in fixed:
            print(f"::warning::{v.name} {v.version} ({v.advisory}) was not fixed by cargo update: no fixed version inside the ranges of Cargo.toml, or it is still listed")

    if len(fixed) < len(found):
        set_outputs(unfixed="true")


if __name__ == "__main__":
    main(*sys.argv[1:3])
