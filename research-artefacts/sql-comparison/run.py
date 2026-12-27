# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Load the historical cases into SQLite, ask every question and compare with expected.json.

Single-file script, standard library only. All reasoning happens in schema.sql and in the
questions; this file only loads records, runs the queries for the stage named in
expected.json, matches the returned rows with the expected ones and prints one line per
question.

Usage:
    python run.py                 all cases, one line per question
    python run.py --show P3.1     also print the returned rows of matching questions
    python run.py --extend        add cases/extension/*.sql, unchanged queries, expected_extension.json

Matching: every expected row needs a returned row with the same item and value whose
options and grounds include the expected ones and whose grounds avoid 'not_on'. A returned
row that no expected row accounts for is reported as EXTRA and never hidden.
Exit code 0 only if nothing failed.
"""

import argparse
import json
import re
import sqlite3
import sys
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parent


@dataclass(frozen=True)
class Row:
    """One returned value with the options it depends on and the claims it rests on."""

    item: str
    value: str
    under: frozenset[str]
    grounds: frozenset[str]
    by_exclusion: frozenset[str]


@dataclass
class Outcome:
    """The comparison of one question at one stage."""

    rows: list[Row]
    excluded: list[tuple[frozenset[str], str, frozenset[str]]]
    contradiction: list[frozenset[str]]
    failures: list[str] = field(default_factory=list)
    extra: list[Row] = field(default_factory=list)


def _labels(claims: str) -> frozenset[str]:
    return frozenset(str(claim).split(".", 1)[1] for claim in json.loads(claims))


def _load(extend: bool) -> sqlite3.Connection:
    connection = sqlite3.connect(":memory:")
    connection.executescript((ROOT / "schema.sql").read_text(encoding="utf-8"))
    connection.execute("PRAGMA foreign_keys = ON")
    paths = sorted((ROOT / "cases").glob("*.sql"))
    if extend:
        paths += sorted((ROOT / "cases" / "extension").glob("*.sql"))
    for path in paths:
        try:
            connection.executescript(path.read_text(encoding="utf-8"))
        except sqlite3.Error as error:
            raise SystemExit(f"FEHLER {path.name}: {error}") from error
    connection.execute(
        "INSERT INTO evaluation (case_id, stage) SELECT case_id, stage FROM stage"
    )
    return connection


def _read_questions() -> dict[str, str]:
    queries: dict[str, str] = {}
    for path in sorted((ROOT / "questions").glob("*.sql")):
        parts = re.split(
            r"^-- question: (\S+)\n", path.read_text(encoding="utf-8"), flags=re.M
        )
        queries.update(zip(parts[1::2], parts[2::2], strict=True))
    return queries


def _ask(
    connection: sqlite3.Connection, query_id: str, query: str, stage: int
) -> Outcome:
    connection.execute("DELETE FROM result")
    connection.execute(query, {"stage": stage})
    key = (query_id.split(".", 1)[0], stage)
    rows = [
        Row(item, value, _labels(under), _labels(grounds), _labels(by_exclusion))
        for item, value, under, grounds, by_exclusion in connection.execute(
            "SELECT item, value, under, grounds, by_exclusion FROM answer"
            " ORDER BY item, under, value, line"
        )
    ]
    excluded = [
        (_labels(under), about, _labels(grounds))
        for under, about, grounds in connection.execute(
            "SELECT DISTINCT under, about, grounds FROM excluded ORDER BY under, rank"
        )
    ]
    contradiction = [
        _labels(grounds)
        for (grounds,) in connection.execute(
            "SELECT grounds FROM contradiction WHERE case_id = ? AND stage = ?", key
        )
    ]
    return Outcome(rows, excluded, contradiction)


def _matches(row: Row, expected: dict[str, Any]) -> bool:
    grounds = row.grounds | row.by_exclusion
    return (
        row.item == expected["item"]
        and row.value == expected["value"]
        and row.under >= set(expected.get("under", []))
        and grounds >= set(expected.get("on", []))
        and not row.grounds & set(expected.get("not_on", []))
    )


def _compare(outcome: Outcome, expected: dict[str, Any]) -> None:
    for wanted in expected["rows"]:
        if not any(_matches(row, wanted) for row in outcome.rows):
            outcome.failures.append(f"missing {json.dumps(wanted, ensure_ascii=False)}")
    outcome.extra = [
        row
        for row in outcome.rows
        if not any(_matches(row, w) for w in expected["rows"])
    ]
    for wanted in expected.get("excluded", []):
        under = set(wanted["under"])
        because = set(wanted["because"])
        if any(row.under >= under for row in outcome.rows):
            outcome.failures.append(f"possible, but should be excluded: {wanted}")
        if not any(u >= under and g >= because for u, _, g in outcome.excluded):
            outcome.failures.append(f"exclusion not explained: {wanted}")
    named = set(expected.get("contradiction", []))
    if named and not any(grounds >= named for grounds in outcome.contradiction):
        outcome.failures.append(f"contradiction not named: {sorted(named)}")
    if outcome.contradiction and not named:
        outcome.failures.append(f"unexpected contradiction: {outcome.contradiction}")


def _join(claims: frozenset[str]) -> str:
    return " ".join(sorted(claims)) or "-"


def _print_detail(outcome: Outcome) -> None:
    for row in outcome.rows:
        mark = "extra" if row in outcome.extra else "row"
        print(f"    {mark}: {row.item} = {row.value} | under {_join(row.under)}")
        print(
            f"        on {_join(row.grounds)} | by exclusion {_join(row.by_exclusion)}"
        )
    for under, about, grounds in outcome.excluded:
        print(f"    excluded: {_join(under)} | {about} | {_join(grounds)}")
    for grounds in outcome.contradiction:
        print(f"    contradiction: {_join(grounds)}")


def main() -> int:
    """Run all questions and return 0 only if every expected answer was returned."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "--show", nargs="*", default=[], help="question prefixes to print in full"
    )
    parser.add_argument(
        "--extend", action="store_true", help="load the extension experiment"
    )
    arguments = parser.parse_args()
    sys.stdout.reconfigure(encoding="utf-8")

    source = ROOT / ("expected_extension.json" if arguments.extend else "expected.json")
    if not source.exists():
        raise SystemExit(
            f"FEHLER {source.name} is missing, write the expected answers first"
        )
    expectations: list[dict[str, Any]] = json.loads(source.read_text(encoding="utf-8"))
    connection = _load(arguments.extend)
    queries = _read_questions()

    counts = {"OK": 0, "EXTRA": 0, "FAIL": 0}
    for expected in expectations:
        query_id, stage = expected["query"], expected["stage"]
        try:
            outcome = _ask(connection, query_id, queries[query_id], stage)
            _compare(outcome, expected)
        except sqlite3.Error as error:
            outcome = Outcome([], [], [], failures=[f"SQL error: {error}"])
        status = "FAIL" if outcome.failures else "EXTRA" if outcome.extra else "OK"
        counts[status] += 1
        print(
            f"{status:5} {expected['question']} ({query_id} at stage {stage}, {len(outcome.rows)} rows)"
        )
        for failure in outcome.failures:
            print(f"    {failure}", file=sys.stderr)
        shown = any(
            expected["question"].startswith(prefix) for prefix in arguments.show
        )
        if shown or status != "OK":
            _print_detail(outcome)
    unsettled = connection.execute(
        "SELECT case_id, stage FROM evaluation WHERE NOT settled"
    ).fetchall()
    print(
        ", ".join(f"{name} {count}" for name, count in counts.items()),
        f"| unsettled {unsettled}",
    )
    return int(counts["FAIL"] > 0)


if __name__ == "__main__":
    raise SystemExit(main())
