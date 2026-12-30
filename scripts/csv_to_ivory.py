# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Prepare a single Ivory commit from complete UTF-8 CSV deliveries (standalone script).

Example: python scripts/csv_to_ivory.py out.ivory --source I index.csv --source R records.csv
--link I ref R citation --on 2026-12-30. Add --escape-backslash for the RI delivery dialect.
The source name, hash and logical row locate a trace. JSON retains every decoded field, including
blanks. Separate machine claims expose nonblank text and possible citation matches. Exact
matches do not assert identity. The delivery is one transaction, so malformed input fails
before publication of any output. No network, database access or model calls.
"""

import argparse
import csv
import hashlib
import io
import json
import re
import sys
import tempfile
from collections import defaultdict
from dataclasses import dataclass
from datetime import date
from pathlib import Path
from typing import TextIO


@dataclass(frozen=True)
class Table:
    name: str
    path: Path
    digest: str
    fields: tuple[str, ...]
    rows: tuple[tuple[str, ...], ...]

    def cells(self, field: str) -> dict[str, str]:
        if field not in self.fields:
            raise ValueError(f"{self.path}: unknown column {field!r}")
        index = self.fields.index(field)
        return {
            f"{self.name}.{n}": row[index]
            for n, row in enumerate(self.rows, 2)
            if row[index].strip()
        }


def read_table(name: str, path: Path, escape: bool) -> Table:
    if not re.fullmatch(r"[A-Za-z][A-Za-z0-9_]*", name) or name == "CsvReader":
        raise ValueError(f"invalid or reserved source name {name!r}")
    raw = path.read_bytes()
    reader = csv.reader(
        io.StringIO(raw.decode("utf-8-sig"), newline=""),
        strict=True,
        escapechar="\\" if escape else None,
    )
    fields = tuple(next(reader, []))
    if not fields or len(set(fields)) != len(fields):
        raise ValueError(f"{path}: missing or repeated header")
    if any(not re.fullmatch(r"[A-Za-z0-9_]+", field) for field in fields):
        raise ValueError(f"{path}: use letters, digits and underscores in column names")
    rows = []
    for n, row in enumerate(reader, 2):
        if len(row) != len(fields):
            raise ValueError(
                f"{path}: record {n} has {len(row)} fields, expected {len(fields)}"
            )
        rows.append(tuple(row))
    if not rows:
        raise ValueError(f"{path}: empty delivery")
    return Table(name, path, hashlib.sha256(raw).hexdigest(), fields, tuple(rows))


def quote(text: str) -> str:
    """Escape input as a single Ivory literal, including embedded script syntax."""
    return (
        '"'
        + re.sub(
            r'["\\\x00-\x1f\x7f-\x9f]',
            lambda m: "\\u{" + format(ord(m[0]), "x") + "}",
            text,
        )
        + '"'
    )


def write_table(out: TextIO, table: Table, origin: str) -> None:
    title = f"{table.path.name} sha256={table.digest}"
    print(f"source {table.name} {origin} {quote(title)}", file=out)
    for n, row in enumerate(table.rows, 2):
        key = f"{table.name}.{n}"
        content = json.dumps(
            dict(zip(table.fields, row, strict=True)), ensure_ascii=False
        )
        print(
            f'trace {key} of {table.name} "record {n}" wording {quote(content)}',
            file=out,
        )
        print(
            f'claim Read.{key} by CsvReader from {key} because "CSV field extraction"',
            file=out,
        )
        print(f"  {key} in_source {table.name}", file=out)
        for field, value in zip(table.fields, row, strict=True):
            if value.strip():
                print(f"  {key} field_{field} {quote(value)}", file=out)


def write_matches(out: TextIO, tables: dict[str, Table], link: list[str]) -> int:
    left, column, right, lookup = link
    if left not in tables or right not in tables:
        raise ValueError("both sources in --link must be declared")
    targets: defaultdict[str, list[str]] = defaultdict(list)
    for target, label in tables[right].cells(lookup).items():
        targets[label].append(target)
    count = 0
    for subject, label in tables[left].cells(column).items():
        for target in targets.get(label, []):
            premises = f"Read.{subject}"
            if target != subject:
                premises += f", Read.{target}"
            print(
                f"claim Link.{subject}.{target} by CsvReader given {premises} "
                f'because "Candidate by exact match of {column} and {lookup}"',
                f"  {subject} candidate {target}",
                sep="\n",
                file=out,
            )
            count += 1
    return count


def prepare(args: argparse.Namespace) -> None:
    dest: Path = args.output
    if dest.exists() and not args.force:
        raise FileExistsError(f"{dest} already exists")
    tables = {}
    for name, file in args.source:
        path = Path(file)
        if name in tables or dest.resolve() == path.resolve():
            raise ValueError("use distinct source names and a separate output file")
        tables[name] = read_table(name, path, args.escape_backslash)
    # Equal contents can come from distinct copies. Only a repeated path
    # would read the very same delivery file twice.
    if len({table.path.resolve() for table in tables.values()}) != len(tables):
        raise ValueError("the same input path was supplied twice")
    origin = "synthetic" if args.synthetic else "historical"
    dialect = "backslash escapes" if args.escape_backslash else "standard quoting"
    with tempfile.TemporaryDirectory(dir=dest.parent) as scratch:
        temp = Path(scratch) / "records"
        with temp.open("w", encoding="utf-8", newline="\n") as out:
            print(f"on {args.on.isoformat()}", file=out)
            print(f'agent CsvReader machine "Ivory CSV reader v1, {dialect}"', file=out)
            for table in tables.values():
                write_table(out, table, origin)
            count = write_matches(out, tables, args.link) if args.link else 0
            print(
                'commit "Preserve CSV occurrences and their machine readings"', file=out
            )
        if args.force:
            temp.replace(dest)
        else:
            dest.hardlink_to(temp)
    print(
        f"[OK] {sum(len(t.rows) for t in tables.values())} rows, {count} candidate pairs"
    )


def main() -> int:
    if sys.platform == "win32":
        sys.stdout.reconfigure(encoding="utf-8")
        sys.stderr.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument(
        "--source", nargs=2, action="append", required=True, metavar=("NAME", "CSV")
    )
    parser.add_argument("--link", nargs=4, metavar=("FROM", "COLUMN", "TO", "COLUMN"))
    parser.add_argument(
        "--on", type=date.fromisoformat, required=True, help="date of extraction"
    )
    parser.add_argument("--escape-backslash", action="store_true")
    parser.add_argument("--synthetic", action="store_true")
    parser.add_argument("--force", action="store_true")
    args = parser.parse_args()
    try:
        prepare(args)
    except (OSError, ValueError, csv.Error) as error:
        print(f"[FEHLER] {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
