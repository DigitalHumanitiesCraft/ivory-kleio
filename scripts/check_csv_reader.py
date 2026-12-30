# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Exercise the CSV reader and native program on synthetic boundary cases (standalone).

python scripts/check_csv_reader.py --ivory target/debug/ivory
"""

import argparse
import csv
import json
import subprocess
import sys
import tempfile
from pathlib import Path


def check(program: Path, folder: Path) -> None:
    script = folder / "delivery"
    db = folder / "db"
    left, right = folder / "one.csv", folder / "copy.csv"
    wording = 'two lines\ncommit "not a command" # \\'
    with left.open("w", newline="", encoding="utf-8-sig") as out:
        csv.writer(out).writerows(
            [["ref", "notes"], ["1520a", wording], ["1520a", wording], ["", "unknown"]]
        )
    right.write_bytes(left.read_bytes())
    convert = [
        sys.executable,
        Path(__file__).with_name("csv_to_ivory.py"),
        script,
        "--source",
        "First",
        left,
        "--source",
        "Second",
        right,
        "--link",
        "First",
        "ref",
        "Second",
        "ref",
        "--on",
        "2026-12-30",
        "--synthetic",
    ]
    subprocess.run(convert, check=True)
    before = script.read_bytes()
    subprocess.run([program, "load", script, db], check=True)
    rows = [
        json.loads(line)
        for line in subprocess.check_output([program, "traces", db]).splitlines()
    ]
    expected = [f"{name}.{n}" for name in ("First", "Second") for n in range(2, 5)]
    if [t["id"] for t in rows] != expected or json.loads(rows[0]["content"])[
        "notes"
    ] != wording:
        raise ValueError("An occurrence or the quoted text changed")
    question = "find ?i, ?r where ?i candidate ?r"
    report = json.loads(
        subprocess.check_output([program, "ask", db, question, "--json"])
    )
    [outcome] = report["outcomes"]
    if [finding["values"] for finding in outcome["findings"]] != [
        {"i": f"First.{i}", "r": f"Second.{r}"} for i in (2, 3) for r in (2, 3)
    ]:
        raise ValueError("Matching lost repeated values or joined blank fields")
    for data in ("a,b\n1,2,3\n", "a,a\n1,2\n", "a,b\n"):
        right.write_text(data, encoding="utf-8")
        failed = subprocess.run([*convert, "--force"], capture_output=True, check=False)
        if failed.returncode == 0 or script.read_bytes() != before:
            raise ValueError("Bad CSV accepted or earlier output damaged")


def main() -> int:
    if sys.platform == "win32":
        sys.stdout.reconfigure(encoding="utf-8")
        sys.stderr.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--ivory", required=True, type=Path)
    try:
        with tempfile.TemporaryDirectory() as folder:
            check(parser.parse_args().ivory.resolve(), Path(folder))
    except (OSError, ValueError, KeyError, subprocess.CalledProcessError) as error:
        print(f"[FEHLER] {error}", file=sys.stderr)
        return 1
    print("[OK] CSV occurrences, quoting, matching and rollback")
    return 0


if __name__ == "__main__":
    sys.exit(main())
