# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Check the two fixed Regesta IV,2 exports with the native executable (standalone).

python scripts/check_regesta.py --ivory target/debug/ivory --sources DIRECTORY
Uses temporary files only. The optional --report must name a new file.
Each measurement includes starting the process and reopening its database.
"""

import argparse
import csv
import hashlib
import json
import subprocess
import sys
import tempfile
from collections import defaultdict
from pathlib import Path
from time import perf_counter

FILES = {
    "R": (
        "RI_004-002-ReggBarbarossa.csv",
        "62ac7b189097521cd7aba73c8fe0d555efee523a404b9c0c4a357adc3488f750",
    ),
    "I": (
        "RI_004-002-RegisterBarbarossa.csv",
        "d3480d14b418b8ece9b8aa55ec0d5e6e824b1c36c1a1907b29a9bf68296293c0",
    ),
}
PAIRS = "find ?i, ?r where ?i candidate ?r"
QUESTION = "find ?n where I.4966 matched_citation ?n"


def require(condition: bool, message: str) -> None:
    if not condition:
        raise ValueError(message)


def reference(
    directory: Path,
) -> tuple[dict[str, dict[str, str]], list[tuple[str, str]]]:
    rows = {}
    targets = defaultdict(list)
    pairs = []
    for source, (filename, digest) in FILES.items():
        path = directory / filename
        require(
            hashlib.sha256(path.read_bytes()).hexdigest() == digest,
            f"Unexpected edition of {filename}",
        )
        with path.open(encoding="utf-8-sig", newline="") as stream:
            for n, row in enumerate(
                csv.DictReader(stream, escapechar="\\", strict=True), 2
            ):
                key = f"{source}.{n}"
                rows[key] = row
                if source == "R":
                    targets[row["identifier"]].append(key)
                else:
                    pairs.extend(
                        (key, target) for target in targets[row["regestaIdentifier"]]
                    )
    require(len(rows) == 41348 and len(pairs) == 37778, "Reference totals changed")
    return rows, sorted(pairs)


def check_traces(lines: bytes, rows: dict[str, dict[str, str]]) -> None:
    for key, line in zip(rows, lines.splitlines(), strict=True):
        trace = json.loads(line)
        source, n = key.split(".")
        filename, digest = FILES[source]
        require(
            json.loads(trace.pop("content")) == rows[key]
            and trace
            == {
                "id": key,
                "source": source,
                "title": f"{filename} sha256={digest}",
                "locator": f"record {n}",
                "origin": "historical",
                "kind": "wording",
                "revision": 1,
            },
            f"Changed trace {key}",
        )


def check_pairs(answer: bytes, pairs: list[tuple[str, str]]) -> None:
    labels = [f"?i = {i}, ?r = {r}" for i, r in pairs]
    first, *grounds = answer.decode().splitlines()
    require(
        first == "always: " + ("; ".join(labels) or "nothing"),
        "Unexpected candidate set",
    )
    for line, label, (i, r) in zip(grounds, labels, pairs, strict=True):
        require(
            line == f"  {label} because Link.{i}.{r} Read.{i} Read.{r}",
            f"Wrong grounds for {label}",
        )


def run(args: argparse.Namespace, work: Path) -> dict:
    rows, pairs = reference(args.sources)
    program = args.ivory.resolve()
    data = work / "delivery.ivory"
    db = work / "native.db"
    revision = work / "revision.ivory"
    times = {}

    def measure(name: str, *command: str | Path) -> bytes:
        start = perf_counter()
        result = subprocess.run(command, stdout=subprocess.PIPE, check=True)
        times[name] = round(perf_counter() - start, 3)
        print(f"[OK] {name} {times[name]} s", file=sys.stderr, flush=True)
        return result.stdout

    def withdraw(at: int, remove: list[tuple[str, str]]) -> None:
        with revision.open("w", encoding="utf-8") as out:
            print("on 2026-12-30", file=out)
            for i, r in remove:
                print(
                    f'withdraw Link.{i}.{r} by CsvReader because "Counterfactual test"',
                    file=out,
                )
            print('commit "Simulated withdrawal"', file=out)
        measure(f"withdraw_at_{at}", program, "append", db, revision, "--at", str(at))

    measure(
        "prepare",
        sys.executable,
        Path(__file__).with_name("csv_to_ivory.py"),
        data,
        "--source",
        "R",
        args.sources / FILES["R"][0],
        "--source",
        "I",
        args.sources / FILES["I"][0],
        "--link",
        "I",
        "regestaIdentifier",
        "R",
        "identifier",
        "--on",
        "2026-12-30",
        "--escape-backslash",
    )
    measure("load", program, "load", data, db)
    size = db.stat().st_size
    traces = measure("traces", program, "traces", db)
    check_traces(traces, rows)
    original = measure("pairs", program, "ask", db, PAIRS)
    check_pairs(original, pairs)
    require(
        measure("whole_collection", program, "ask", db, PAIRS, "--everything")
        == original,
        "Selection differs",
    )
    revision.write_text(
        """on 2026-12-30
agent Experiment machine "Hypothetical reference test"
claim Match by Experiment assumed because "What citation is shared by the possible targets?"
  I.4966 matched_citation ?n if I.4966 candidate ?r, ?r field_identifier ?n
commit "Compare the citation paths"
""",
        encoding="utf-8",
    )
    measure("hypothesis", program, "append", db, revision, "--at", "1")
    saved = work / "hypothesis.json"
    saved.write_bytes(
        measure("record", program, "ask", db, QUESTION, "--json", "--by", "Experiment")
    )
    require(
        json.loads(saved.read_bytes())["requested_by"] == "Experiment",
        "Missing requester",
    )
    dropped = [pair for pair in pairs if rows[pair[1]]["uid"] == "134544"]
    kept = [pair for pair in pairs if rows[pair[1]]["uid"] != "134544"]
    require(len(dropped) == 12, "Unexpected ambiguous references")
    # Preview the opposite choice and the loss of both targets without writing.
    for label, omissions in (
        ("other_target", {"134545"}),
        ("neither_target", {"134544", "134545"}),
    ):
        options = []
        expected_pairs = []
        for i, r in pairs:
            if rows[r]["uid"] in omissions:
                options.extend(["--without", f"Link.{i}.{r}"])
            else:
                expected_pairs.append((i, r))
        check_pairs(measure(label, program, "ask", db, PAIRS, *options), expected_pairs)
    withdraw(2, dropped)
    diff = json.loads(measure("same_value", program, "compare", db, "2", "3", QUESTION))
    require(
        diff["changes"]["findings"] is False and diff["changes"]["supports"] is True,
        "Support change lost",
    )
    for key, links in (("before", pairs), ("after", kept)):
        snapshot = diff[key]
        [outcome] = snapshot["outcomes"]
        [finding] = outcome["findings"]
        expected = [
            sorted([f"Link.{i}.{r}", "Match", f"Read.{i}", f"Read.{r}"])
            for i, r in links
            if i == "I.4966"
        ]
        require(
            finding["values"] == {"n": json.dumps(rows["I.4966"]["regestaIdentifier"])}
            and sorted(finding["grounds"]) == expected
            and not finding["grounds_truncated"],
            f"Wrong citation paths {key}",
        )
        require(
            snapshot["interpretations"]["Match"]["assumed"]
            and snapshot["interpretations"]["Match"]["agent"] == "Experiment",
            "Rule attribution lost",
        )
    check_pairs(measure("remaining_pairs", program, "ask", db, PAIRS), kept)
    withdraw(3, kept)
    check_pairs(measure("no_pairs", program, "ask", db, PAIRS), [])
    final = json.loads(
        measure("consequence", program, "compare", db, "3", "4", QUESTION)
    )
    require(
        final["changes"]["findings"] is True
        and not final["after"]["outcomes"][0]["findings"],
        "Derived citation survived",
    )
    citation = json.loads(
        measure(
            "wording",
            program,
            "ask",
            db,
            "find ?n where I.4966 field_regestaIdentifier ?n",
            "--json",
        )
    )
    [original_reading] = citation["outcomes"][0]["findings"]
    require(
        original_reading["grounds"] == [["Read.I.4966"]]
        and original_reading["values"]
        == {"n": json.dumps(rows["I.4966"]["regestaIdentifier"])}
        and citation["interpretations"]["Read.I.4966"]["agent"] == "CsvReader"
        and citation["agents"]["CsvReader"]["kind"] == "machine"
        and json.loads(citation["traces"]["I.4966"]["content"]) == rows["I.4966"],
        "The original register reading or its attribution changed",
    )
    require(
        measure("preservation", program, "traces", db) == traces,
        "Source occurrences changed",
    )
    require(
        measure("replay", program, "ask", db, PAIRS, "--at", "1") == original,
        "Revision one changed",
    )
    measure("verify", program, "verify", db)
    data.write_bytes(measure("export", program, "export", db))
    restored = work / "reloaded.db"
    measure("reload", program, "load", data, restored)
    measure("reproduce", program, "reproduce", restored, saved)
    require(
        measure("reexport", program, "export", restored) == data.read_bytes(),
        "Export round trip changed",
    )
    return {
        "sources": FILES,
        "traces": len(rows),
        "candidate_pairs": len(pairs),
        "unmatched_regesta": len(
            {k for k in rows if k.startswith("R.")} - {r for _, r in pairs}
        ),
        "pairs_after_first_withdrawal": len(kept),
        "pairs_after_final_withdrawal": 0,
        "initial_database_bytes": size,
        "elapsed_seconds": times,
    }


def main() -> int:
    if sys.platform == "win32":
        sys.stdout.reconfigure(encoding="utf-8")
        sys.stderr.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--ivory", type=Path, required=True)
    parser.add_argument("--sources", type=Path, required=True)
    parser.add_argument("--report", type=Path)
    args = parser.parse_args()
    try:
        if args.report and args.report.exists():
            raise FileExistsError(args.report)
        with tempfile.TemporaryDirectory() as work:
            result = json.dumps(run(args, Path(work)), indent=2)
        if args.report:
            with args.report.open("x", encoding="utf-8") as out:
                print(result, file=out)
        print(result)
    except (
        OSError,
        ValueError,
        KeyError,
        IndexError,
        csv.Error,
        subprocess.CalledProcessError,
    ) as error:
        print(f"[FEHLER] {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
