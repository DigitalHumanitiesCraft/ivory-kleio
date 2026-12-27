# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Side measurements for REPORT.md, separate from the comparison in run.py.

1. Quantities, case 1: R9 read literally (12 lb are the four quarters without other income).
2. Cost of deriving P3 with additional open choices that change nothing.

Usage: python probe.py
"""

import sqlite3
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent


def _load_case(case_id: str) -> sqlite3.Connection:
    connection = sqlite3.connect(":memory:")
    for path in (ROOT / "schema.sql", ROOT / "cases" / f"{case_id}.sql"):
        connection.executescript(path.read_text(encoding="utf-8"))
    return connection


def _evaluate(connection: sqlite3.Connection, case_id: str, stage: int) -> float:
    start = time.perf_counter()
    connection.execute(
        "INSERT INTO evaluation (case_id, stage) VALUES (?, ?)", (case_id, stage)
    )
    return time.perf_counter() - start


def _read_r9_literally() -> list[tuple[str, str]]:
    connection = _load_case("N1")
    connection.executescript("""
        DELETE FROM term WHERE restriction IN (SELECT id FROM restriction WHERE claim = 'N1.R9');
        DELETE FROM restriction WHERE claim = 'N1.R9';
        INSERT INTO linear VALUES ('N1.R9', 0, 0, '{"N1.q1.receipt": 1, "N1.q2.receipt": 1,
          "N1.q3.receipt": 1, "N1.q4.receipt": 1, "N1.lb": -12}');
    """)
    _evaluate(connection, "N1", 2)
    return connection.execute(
        "SELECT quantity, text FROM possible JOIN range USING (world) WHERE property = 'receipt'"
    ).fetchall()


def _time_choices(extra: int) -> tuple[int, float]:
    connection = _load_case("P3")
    for number in range(extra):
        choice = f"P3.extra{number}"
        connection.execute("INSERT INTO choice VALUES (?, NULL, '')", (choice,))
        for claim in (f"{choice}a", f"{choice}b"):
            connection.execute(
                "INSERT INTO claim (id, kind, text) VALUES (?, 'rule', '')", (claim,)
            )
            connection.execute("INSERT INTO assertion (claim) VALUES (?)", (claim,))
            connection.execute(
                "INSERT INTO option (choice, claim) VALUES (?, ?)", (choice, claim)
            )
    seconds = _evaluate(connection, "P3", 0)
    worlds = connection.execute("SELECT count(*) FROM any_world").fetchone()[0]
    return worlds, seconds


def main() -> None:
    """Print both measurements."""
    for quantity, text in _read_r9_literally():
        print(quantity, text)
    for extra in range(0, 8):
        worlds, seconds = _time_choices(extra)
        print(f"{2 + extra} choices, {worlds} combinations, {seconds:.2f} s")


if __name__ == "__main__":
    main()
