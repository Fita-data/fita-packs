#!/usr/bin/env python3
"""Regenerates the bank register of every pack from an official source.

Every pack with a `data/banks.csv` gets the banks of its country from the bank
registry of the schwifty package (MIT), which compiles the official registers,
such as the Registro de Entidades of the Banco de España. The release used is
written to `data/banks.version`, so each change is traceable.

    python3 scripts/update_banks.py            # update to the latest release
    python3 scripts/update_banks.py --check    # change nothing, exit 1 if out of date
    python3 scripts/update_banks.py --version 2026.10.1

Only the Python standard library is needed. The download is checked against
the SHA-256 that PyPI publishes. A new country pack opts in by adding a
`data/banks.csv` with the header `bank_code,bic,name`.
"""

import argparse
import csv
import hashlib
import io
import json
import re
import sys
import urllib.error
import urllib.parse
import urllib.request
import zipfile
from pathlib import Path

PACKAGE = "schwifty"
PYPI = "https://pypi.org/pypi"
HEADER = ["bank_code", "bic", "name"]
# Refuse to drop more than this share of a country's bank codes at once, which
# would more likely be a broken upstream release than closed banks.
MAX_SHRINK = 0.2

PACKS = Path(__file__).resolve().parent.parent / "packs"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--check", action="store_true", help="change nothing, exit 1 if a file would change")
    parser.add_argument("--version", help=f"{PACKAGE} release to use, the latest by default")
    parser.add_argument("--allow-shrink", action="store_true", help=f"accept losing more than {MAX_SHRINK:.0%} of the codes")
    args = parser.parse_args()

    packs = sorted(path.parent.parent for path in PACKS.glob("*/data/banks.csv"))
    if not packs:
        print("no pack has a data/banks.csv", file=sys.stderr)
        return 1

    version, registry = download_registry(args.version)
    out_of_date = False
    for pack in packs:
        country = pack_country(pack)
        rows = registry_rows(registry, country)
        banks_file = pack / "data" / "banks.csv"
        version_file = pack / "data" / "banks.version"
        new_text = render(rows)
        new_version = f"{PACKAGE} {version}\n"
        old_text = banks_file.read_text(encoding="utf-8")
        old_version = version_file.read_text(encoding="utf-8") if version_file.exists() else ""

        report(pack.name, parse(old_text), rows)
        if new_text == old_text and new_version == old_version:
            print(f"{pack.name}: up to date with {PACKAGE} {version}")
            continue
        out_of_date = True
        if args.check:
            print(f"{pack.name}: out of date, run scripts/update_banks.py")
            continue
        old_codes = {code for code, _ in parse(old_text)}
        new_codes = {code for code, _, _ in rows}
        lost = len(old_codes - new_codes)
        if old_codes and lost > MAX_SHRINK * len(old_codes) and not args.allow_shrink:
            print(
                f"{pack.name}: {lost} of {len(old_codes)} bank codes would go, refusing "
                f"without --allow-shrink",
                file=sys.stderr,
            )
            return 1
        banks_file.write_text(new_text, encoding="utf-8")
        version_file.write_text(new_version, encoding="utf-8")
        print(f"{pack.name}: updated to {PACKAGE} {version}")
    return 1 if args.check and out_of_date else 0


def download_registry(version: str | None) -> tuple[str, dict[str, bytes]]:
    """The release used and every file of its bank registry, by file name."""
    url = f"{PYPI}/{PACKAGE}/json"
    project = json.loads(fetch(url))
    version = version or project["info"]["version"]
    if version not in project["releases"]:
        raise SystemExit(f"{PACKAGE} has no release {version}")
    wheels = [f for f in project["releases"][version] if f["filename"].endswith(".whl")]
    if len(wheels) != 1:
        raise SystemExit(f"expected one wheel for {PACKAGE} {version}, found {len(wheels)}")
    wheel = wheels[0]
    # Mirrors of PyPI may give the link relative to the page.
    data = fetch(urllib.parse.urljoin(url, wheel["url"]))
    if hashlib.sha256(data).hexdigest() != wheel["digests"]["sha256"]:
        raise SystemExit(f"{wheel['filename']}: SHA-256 does not match the one PyPI publishes")
    registry = {}
    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        for name in archive.namelist():
            if name.startswith(f"{PACKAGE}/bank_registry/") and name.endswith(".json"):
                registry[name.rsplit("/", 1)[1]] = archive.read(name)
    return version, registry


def fetch(url: str) -> bytes:
    try:
        with urllib.request.urlopen(url, timeout=120) as response:
            return response.read()
    except (urllib.error.URLError, TimeoutError) as error:
        raise SystemExit(f"cannot download {url}: {error}") from None


def pack_country(pack: Path) -> str:
    """The `country` of the pack manifest, such as `ES`."""
    manifest = (pack / "pack.yaml").read_text(encoding="utf-8")
    match = re.search(r"^country:\s*([A-Z]{2})\s*$", manifest, re.MULTILINE)
    if not match:
        raise SystemExit(f"{pack.name}/pack.yaml: no two letter country")
    return match.group(1)


def registry_rows(registry: dict[str, bytes], country: str) -> list[tuple[str, str, str]]:
    """One row per bank code and BIC of `country`, sorted, with the first name seen."""
    pattern = re.compile(rf"^(generated|manual)_{country.lower()}\.json$")
    files = sorted(name for name in registry if pattern.match(name))
    if not files:
        raise SystemExit(f"{PACKAGE} has no bank registry for {country}")
    rows: dict[tuple[str, str], str] = {}
    for name in files:
        for entry in json.loads(registry[name]):
            if entry.get("country_code") != country:
                continue
            key = (entry["bank_code"].strip(), (entry.get("bic") or "").strip().upper())
            rows.setdefault(key, entry.get("name", "").strip())
    return [(code, bic, name) for (code, bic), name in sorted(rows.items())]


def render(rows: list[tuple[str, str, str]]) -> str:
    out = io.StringIO()
    writer = csv.writer(out, lineterminator="\n")
    writer.writerow(HEADER)
    writer.writerows(rows)
    return out.getvalue()


def parse(text: str) -> list[tuple[str, str]]:
    reader = csv.reader(io.StringIO(text))
    next(reader, None)
    return [(row[0], row[1]) for row in reader if row]


def report(pack: str, old: list[tuple[str, str]], new: list[tuple[str, str, str]]) -> None:
    """Prints the bank codes and BICs that come and go, for the reviewer."""
    old_codes, new_codes = {c for c, _ in old}, {c for c, _, _ in new}
    old_bics, new_bics = {b for _, b in old if b}, {b for _, b, _ in new if b}
    for label, items in [
        ("new bank codes", new_codes - old_codes),
        ("removed bank codes", old_codes - new_codes),
        ("new BICs", new_bics - old_bics),
        ("removed BICs", old_bics - new_bics),
    ]:
        if items:
            shown = sorted(items)[:20]
            more = f" and {len(items) - len(shown)} more" if len(items) > len(shown) else ""
            print(f"{pack}: {label} ({len(items)}): {', '.join(shown)}{more}")


if __name__ == "__main__":
    sys.exit(main())
