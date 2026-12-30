# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Check the two fixed Regesta IV,2 exports with the native executable (standalone).

python scripts/check_regesta.py --ivory target/debug/ivory --sources DIRECTORY
Use --report to keep the measurements and --keep-year-study to keep the native
database with competing search years. Each destination must be a new file.
Each measurement includes starting the process and reopening its database.
"""

import argparse
import csv
import hashlib
import json
import shutil
import subprocess
import sys
import tempfile
from collections import defaultdict
from datetime import date
from itertools import product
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


def import_positions(
    rows: dict[str, dict[str, str]], pairs: list[tuple[str, str]]
) -> dict[str, int]:
    """Derive the record order independently from CSV row numbers."""
    positions = {"CsvReader": 0}
    for key in rows:
        source, n = key.split(".")
        if n == "2":
            positions[source] = len(positions)
        positions[key] = len(positions)
        positions[f"Read.{key}"] = len(positions)
    for i, r in sorted(
        pairs, key=lambda pair: (positions[pair[0]], positions[pair[1]])
    ):
        positions[f"Link.{i}.{r}"] = len(positions)
    return positions


def check_traces(
    lines: bytes, rows: dict[str, dict[str, str]], positions: dict[str, int]
) -> None:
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
                "position": positions[key],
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


def check_witnesses(
    finding: dict, rows: dict[str, dict[str, str]], anchor: str, field: str
) -> None:
    # Each extraction begins with source membership. CSV field positions count
    # nonblank columns in header order. A link presupposes two entire readings,
    # but a lookup uses just its own statement and the requested target field.
    for grounds, witness in zip(finding["grounds"], finding["witnesses"], strict=True):
        [link] = [name for name in grounds if name.startswith("Link.")]
        if anchor.startswith("R."):
            variable, target = (
                "i",
                link.removeprefix("Link.").removesuffix(f".{anchor}"),
            )
        else:
            variable, target = "r", link.removeprefix(f"Link.{anchor}.")
        columns = [key for key, value in rows[target].items() if value.strip()]
        claims = [[link, 0], [f"Read.{target}", 1 + columns.index(field)]]
        value = json.dumps(rows[target][field], ensure_ascii=False)
        application = {
            "at": "question",
            "bindings": {variable: target, "x": value},
            "within": [],
            "holds": "certain",
        }
        if field == "identifier":
            claims.insert(1, ["Match", 0])
            application.update(
                at=["Match", 0],
                bindings={"r": target, "n": value},
                subject=anchor,
                property="matched_citation",
                value=value,
                denied=False,
            )
        require(
            witness
            == {"claims": claims, "reported": [], "applications": [application]},
            f"Wrong witness for {anchor}, {field}",
        )


def split_links(
    rows: dict[str, dict[str, str]], pairs: list[tuple[str, str]]
) -> tuple[list[tuple[str, str]], list[tuple[str, str]]]:
    """Partition the contested links by row order within each identical pair."""
    regesta = [
        r for r in rows if r.startswith("R.") and rows[r]["uid"] in {"134544", "134545"}
    ]
    grouped = defaultdict(list)
    for i, r in pairs:
        if r in regesta:
            grouped[rows[i]["id"]].append((i, r))
    require(len(regesta) == 2 and len(grouped) == 6, "Unexpected ambiguous citation")
    parallel = []
    crossed = []
    for links in grouped.values():
        occurrences = sorted({i for i, _ in links}, key=lambda i: int(i[2:]))
        require(len(occurrences) == 2, "Expected two occurrences of the same ID")
        early, late = occurrences
        require(
            rows[early] == rows[late]
            and sorted(links) == sorted((i, r) for i in (early, late) for r in regesta),
            "Expected two equal occurrences with both candidate targets",
        )
        parallel.extend([(early, regesta[0]), (late, regesta[1])])
        crossed.extend([(early, regesta[1]), (late, regesta[0])])
    return sorted(parallel), sorted(crossed)


def check_reverse(
    report: dict,
    rows: dict[str, dict[str, str]],
    links: dict[str, str],
    regest: str,
    assignment: str,
    at: int,
) -> None:
    """Resolve the cited claims and check the surviving rows independently of the edit."""
    [outcome] = report["outcomes"]
    require(
        report["question"] == f"find ?x where ?i candidate {regest}, ?i field_id ?x"
        and report["view"] == {"agent": None, "kind": "open", "without": []}
        and not report["contradictions"]
        and not outcome["gaps"]
        and outcome["combinations"] == outcome["under"] == [[]]
        and all(
            not f["by_combination"] and not f["within"] for f in outcome["findings"]
        ),
        f"Unexpected reverse question, scope or branches for {regest} at {at}",
    )
    readings = report["interpretations"]
    for key, trace in report["traces"].items():
        require(
            json.loads(trace["content"]) == rows[key]
            and trace["source"] == key[0]
            and trace["locator"] == f"record {key[2:]}"
            and readings[f"Read.{key}"]["traces"] == [key],
            f"Wrong source for {key} at {at}",
        )
    require(
        all(item["agent"] == "CsvReader" for item in readings.values()),
        f"Changed attribution for {regest} at {at}",
    )
    for i, link in links.items():
        value = json.dumps(rows[i]["id"], ensure_ascii=False)
        require(
            readings[link]["claims"]
            == [{"kind": "statement", "text": f"{i} candidate {regest}"}]
            and readings[link]["premises"] == [f"Read.{i}", f"Read.{regest}"]
            and readings[f"Read.{i}"]["claims"][1]
            == {"kind": "statement", "text": f"{i} field_id {value}"},
            f"Wrong claim for {link} at {at}",
        )
    # Fixed addresses read from the pinned exports, independent of split_links.
    if at == 2 and regest in {"R.1830", "R.1831"}:
        early = [4966, 10200, 16572, 27137, 35771, 35774]
        late = [4968, 10282, 16603, 27138, 35772, 35775]
        expected = {
            "parallel": {"R.1830": early, "R.1831": late},
            "crossed": {"R.1830": late, "R.1831": early},
        }[assignment][regest]
        actual = [
            app["bindings"]["i"]
            for f in outcome["findings"]
            for witness in f["witnesses"]
            for app in witness["applications"]
        ]
        require(
            sorted(actual) == sorted(f"I.{n}" for n in expected),
            f"Wrong surviving occurrences for {assignment} assignment at {regest}",
        )


def check_register(
    program: Path,
    db: Path,
    rows: dict[str, dict[str, str]],
    pairs: list[tuple[str, str]],
    positions: dict[str, int],
    dropped: list[tuple[str, str]],
    *,
    assignment: str | None = None,
) -> int:
    """Compare one direction of the register links before and after a revision."""
    reverse = assignment is not None
    targets: dict[str, dict[str, str]] = defaultdict(dict)
    for i, r in pairs:
        anchor, target = (r, i) if reverse else (i, r)
        targets[anchor][target] = f"Link.{i}.{r}"
    withdrawn = {f"Link.{i}.{r}": pos for pos, (i, r) in enumerate(dropped)}
    affected = {"R.1830", "R.1831"} if reverse else {i for i, _ in dropped}
    fields = ("id",) if reverse else ("locality_string", "date_string")
    questions = {
        f"{key}.{field}": (key, field)
        for key in rows
        if key.startswith("R." if reverse else "I.")
        for field in fields
    }
    expected = sorted(name for name, (key, _) in questions.items() if key in affected)
    reason = "Test one occurrence per target" if reverse else "Compare two questions"
    script = ["on 2026-12-30"]
    script.extend(
        f'withdraw Link.{i}.{r} by CsvReader because "{reason}"' for i, r in dropped
    )
    script.append('commit "Compare answers across the register"')

    def check_fields(report: dict, anchor: str, field: str, at: int) -> None:
        # A withdrawn link remains part of the history of the question.
        links = targets[anchor]
        traces = {anchor, *links} if links else set()
        sections = {
            "agents": {"CsvReader"} if links else set(),
            "sources": {"I", "R"} if links else set(),
            "traces": traces,
            "interpretations": {f"Read.{key}" for key in traces} | set(links.values()),
        }
        for section, keys in sections.items():
            require(
                report[section].keys() == keys,
                f"Wrong {section} for {anchor} {field} at {at}",
            )
            for key, record in report[section].items():
                require(
                    record["recorded_at"]
                    == {"revision": 1, "position": positions[key]},
                    f"Wrong location for {key} in {anchor} {field} at {at}",
                )
        if assignment is not None:
            check_reverse(report, rows, links, anchor, assignment, at)
        decisions = [
            {
                "about": link,
                "agent": "CsvReader",
                "verdict": "withdraw",
                "decided_on": "2026-12-30",
                "grounds": reason,
                "recorded_at": {"revision": 2, "position": pos},
            }
            for link, pos in withdrawn.items()
            if at == 2 and link in links.values()
        ]
        require(
            report["decisions"] == decisions, f"Wrong withdrawals for {anchor} at {at}"
        )
        wanted = defaultdict(list)
        for target, link in links.items():
            value = rows[target][field]
            if value.strip() and (at == 1 or link not in withdrawn):
                wanted[json.dumps(value, ensure_ascii=False)].append(
                    sorted([link, f"Read.{anchor}", f"Read.{target}"])
                )
        [outcome] = report["outcomes"]
        findings = outcome["findings"]
        if reverse:
            require(
                not report["contradictions"]
                and not outcome["gaps"]
                and {json.loads(value) for value in wanted}
                == {rows[i]["id"] for i in links},
                f"Unexpected register ID coverage for {anchor} at {at}",
            )
        for finding in findings:
            require(
                finding["holds"] == "certain"
                and finding["denied"] is False
                and finding["values"].keys() == {"x"},
                f"Expected a positive assertion for {anchor} {field} at {at}",
            )
            check_witnesses(finding, rows, anchor, field)
        actual = {v["values"]["x"]: sorted(v["grounds"]) for v in findings}
        require(
            len(actual) == len(findings)
            and actual == wanted
            and not any(v["grounds_truncated"] for v in findings),
            f"Wrong {field} or grounds for {anchor}",
        )

    # Stream the reports. Holding both revisions in memory duplicates the source
    # text at every reference. Only a digest of each initial report is needed.
    before = {}
    changed = []
    current = hashlib.sha256()
    with tempfile.TemporaryFile() as requests:

        def send(**command: object) -> None:
            requests.write((json.dumps(command) + "\n").encode())

        for name, (key, field) in questions.items():
            send(
                op="watch",
                name=name,
                question=f"find ?x where ?i candidate {key}, ?i field_id ?x"
                if reverse
                else f"find ?x where {key} candidate ?r, ?r field_{field} ?x",
            )
        for revision in (1, 2):
            if revision == 2:
                send(op="checkpoint")
                send(op="append", script="\n".join(script), at=1)
            for name in questions:
                send(op="report", name=name)
        requests.seek(0)
        with subprocess.Popen(
            [program, "session", db], stdin=requests, stdout=subprocess.PIPE
        ) as process:
            output = process.stdout
            if output is None:
                raise RuntimeError("Missing session output")

            def receive(at: int) -> dict:
                line = output.readline()
                result = json.loads(line)
                require(result["ok"], result.get("error", "Session failed"))
                require(result["revision"] == at, "Unexpected register revision")
                if at == 2 and "report" in result:
                    current.update(line)
                return result

            for name in questions:
                require(receive(1)["name"] == name, "Wrong registration")
            for revision in (1, 2):
                if revision == 2:
                    checkpoint = receive(1)["checkpoint"]
                    require(
                        len(checkpoint["questions"]) == len(questions),
                        "Missing questions",
                    )
                    event = receive(2)
                    for key in ("changed", "recomputed", "reselected"):
                        require(
                            event[key] == expected,
                            f"Unexpected register impact in {key}",
                        )
                    require(
                        not event["uncertain_grounds"] and not event["rechecked"],
                        "Incomplete register impact",
                    )
                for name, (key, field) in questions.items():
                    reply = receive(revision)
                    require(reply["name"] == name, f"Wrong reply for {name}")
                    report = reply["report"]
                    require(
                        report.pop("revision") == revision, f"Stale report for {name}"
                    )
                    check_fields(report, key, field, revision)
                    digest = hashlib.sha256(
                        json.dumps(report, ensure_ascii=False, sort_keys=True).encode()
                    ).digest()
                    if revision == 1:
                        before[name] = digest
                    elif digest != before[name]:
                        changed.append(name)
            require(
                not output.read() and process.wait() == 0,
                "Unexpected session output or failure",
            )
        # Replay the edit in another process. Check the entire ordered stream,
        # including the revision number, attribution, evidence and effort.
        requests.seek(0)
        requests.truncate()
        send(op="resume", checkpoint=checkpoint)
        for name in questions:
            send(op="report", name=name)
        requests.seek(0)
        with subprocess.Popen(
            [program, "session", db], stdin=requests, stdout=subprocess.PIPE
        ) as process:
            output = process.stdout
            if output is None:
                raise RuntimeError("Missing resumed output")
            restored = json.loads(output.readline())
            require(restored.get("ok") and restored["revision"] == 2, "Resume failed")
            require(
                restored["events"] == [{k: v for k, v in event.items() if k != "ok"}],
                "Lost revision event",
            )
            replay = hashlib.sha256()
            for line in output:
                replay.update(line)
            require(
                process.wait() == 0 and replay.digest() == current.digest(),
                "Resumed reports differ",
            )
    require(
        sorted(changed) == expected,
        "Report differences disagree with the expected impact",
    )
    return len(questions)


def check_contradictions(
    program: Path,
    db: Path,
    rows: dict[str, dict[str, str]],
    pairs: list[tuple[str, str]],
) -> int:
    """Challenge the two possible targets independently on a disposable copy."""
    targets = defaultdict(list)
    for i, r in pairs:
        targets[i].append(r)
    ambiguous = sorted(i for i, rs in targets.items() if len(rs) > 1)
    require(len(ambiguous) == 12, "Unexpected ambiguous rows")
    control = next(i for i, rs in targets.items() if len(rs) == 1)
    watched = [*ambiguous, control]
    commands = [
        {"op": "watch", "name": i, "question": f"find ?r where {i} candidate ?r"}
        for i in watched
    ]
    reports = [{"op": "report", "name": i} for i in watched]
    commands.extend(reports)
    expected = {}
    for at, uid in [(1, "134544"), (3, "134545")]:
        add = ['agent Experiment machine "Hypothetical challenge"'] if at == 1 else []
        remove = []
        for i in ambiguous:
            [r] = [r for r in targets[i] if rows[r]["uid"] == uid]
            denial = f"Exclude.{uid}.{i}"
            add.extend(
                [
                    f'claim {denial} by Experiment assumed because "Counterfactual"',
                    f'  not {i} candidate {r} if {r} field_uid "{uid}"',
                    f'  {i} challenged {r} if {r} field_uid "{uid}"',
                ]
            )
            remove.append(f'withdraw {denial} by Experiment because "End trial"')
            expected[at + 1, i] = denial, r
        for rev, edits in [(at, add), (at + 1, remove)]:
            script = "\n".join(["on 2026-12-30", *edits, 'commit "Test exclusions"'])
            commands.append({"op": "append", "at": rev, "script": script})
            commands.extend(reports)
            if rev == at:
                # The trial question names only the challenge. The dispute
                # must bring the original candidate and its premises into scope.
                for i in ambiguous:
                    name = f"trial.{i}"
                    commands.extend(
                        [
                            {
                                "op": "watch",
                                "name": name,
                                "question": f"find ?r where {i} challenged ?r",
                            },
                            {"op": "report", "name": name},
                            {"op": "forget", "name": name},
                        ]
                    )

    stream = "".join(json.dumps(command) + "\n" for command in commands).encode()
    replies = subprocess.run(
        [program, "session", db], input=stream, stdout=subprocess.PIPE, check=True
    ).stdout.splitlines()
    revision = 1
    for command, line in zip(commands, replies, strict=True):
        reply = json.loads(line)
        require(reply["ok"], reply.get("error", "Session failed"))
        if command["op"] == "append":
            revision += 1
            require(reply["changed"] == ambiguous, "Wrong effect of a challenge")
        require(reply["revision"] == revision, "Unexpected challenge revision")
        if command["op"] != "report":
            continue
        name = command["name"]
        i = name.removeprefix("trial.")
        report = reply["report"]
        require(
            reply["name"] == name and report["revision"] == revision, "Stale report"
        )
        if (revision, i) not in expected:
            [outcome] = report["outcomes"]
            require(
                not report["contradictions"]
                and not report.get("contradiction_evidence")
                and "relevance" not in report["search"]
                and all(
                    f["holds"] == "certain"
                    and f["denied"] is False
                    and f["grounds"]
                    == [sorted([f"Link.{i}.{r}", f"Read.{i}", f"Read.{r}"])]
                    and not f["grounds_truncated"]
                    for f in outcome["findings"]
                    for r in [f["values"]["r"]]
                )
                and sorted(f["values"]["r"] for f in outcome["findings"])
                == sorted(targets[i]),
                f"Expected the original candidates for {i}",
            )
            continue
        denial, r = expected[revision, i]
        link = f"Link.{i}.{r}"
        grounds = sorted([denial, link, f"Read.{i}", f"Read.{r}"])
        initial = {denial, f"Read.{r}"}
        steps = []
        if name == i:
            initial.add(f"Read.{i}")
            for target in targets[i]:
                initial.update([f"Link.{i}.{target}", f"Read.{target}"])
        else:
            steps.append(
                {
                    "via": "dispute",
                    "side": sorted(initial),
                    "added": sorted([link, f"Read.{i}"]),
                }
            )
        require(
            report["search"]["relevance"]
            == {"question": sorted(initial), "steps": steps}
            and report["relevant"] == sorted(initial | set(grounds)),
            f"Wrong relevance of {denial} for {name}",
        )
        columns = [key for key, value in rows[r].items() if value.strip()]
        claims = [[denial, 0], [link, 0], [f"Read.{r}", 1 + columns.index("uid")]]
        [proof] = report["contradiction_evidence"]
        require(
            not report["outcomes"]
            and report["contradictions"] == [grounds]
            and proof
            == {
                "combination": [],
                "kind": "denial",
                "grounds": grounds,
                "witness": {
                    "claims": claims,
                    "reported": [],
                    "applications": [
                        {
                            "at": [denial, 0],
                            "bindings": {},
                            "subject": i,
                            "property": "candidate",
                            "value": r,
                            "denied": True,
                            "within": [],
                            "holds": "certain",
                        }
                    ],
                },
            }
            and report["interpretations"][denial]["assumed"]
            and report["interpretations"][denial]["agent"] == "Experiment"
            and report["agents"]["Experiment"]["recorded_at"]
            == {"revision": 2, "position": 0}
            and report["interpretations"][denial]["recorded_at"]
            == {
                "revision": revision,
                "position": ambiguous.index(i) + int(revision == 2),
            }
            and report["interpretations"][link]["agent"] == "CsvReader"
            and all(
                json.loads(report["traces"][k]["content"]) == rows[k] for k in (i, r)
            ),
            f"Wrong conflict evidence for {i} at revision {revision}",
        )
    return len(expected)


def check_dates(
    program: Path,
    db: Path,
    rows: dict[str, dict[str, str]],
    pairs: list[tuple[str, str]],
) -> dict:
    """Compare endpoint separation with the self-difference of a possible day."""
    script = [
        "on 2026-12-30",
        'agent Window machine "Date experiment"',
        'context style "Hypothetical Julian labels"',
        'context day "Day"',
        'claim Era by Window assumed because "Test the two structured CSV endpoints"',
        '  style calendar "julian"',
        '  style year_begins "01-01"',
    ]
    expected = {}
    commands = []
    backwards = []
    points = 0
    for key, row in rows.items():
        if not key.startswith("R."):
            continue
        a, b = (date.fromisoformat(row[field]) for field in ("start_date", "end_date"))
        # Julian and Gregorian labels have the same leap years in this interval.
        require(min(a, b).year > 1100 and max(a, b).year < 1200, "Review leap years")
        offset = (b - a).days
        script.extend(
            [
                f'claim Dates.{key} by Window given Read.{key} because "CSV start and end labels"',
                f"  {key} first_label {a} @style",
                f"  {key} last_label {b} @style",
            ]
        )
        values = {"offset": f"{offset} [day]"}
        body = f"{key} first_label ?a, {key} last_label ?b, ?offset := ?b - ?a"
        if offset < 0:
            backwards.append(key)
        else:
            points += int(offset == 0)
            script.append(f"  {key} possible_date {a}..{b} @style")
            body += f", {key} possible_date ?d, ?delta := ?d - ?d"
            values["delta"] = "0 [day]"
        expected[key] = values
        names = ", ".join(f"?{name}" for name in values)
        commands.append(
            {"op": "watch", "name": key, "question": f"find {names} where {body}"}
        )
        commands.append({"op": "report", "name": key})
    script.append('commit "Compare structured dates"')
    edit = db.with_suffix(".ivory")
    edit.write_text("\n".join(script) + "\n", encoding="utf-8")
    subprocess.run(
        [program, "append", db, edit, "--at", "1"], check=True, stdout=subprocess.PIPE
    )
    stream = "".join(json.dumps(command) + "\n" for command in commands).encode()
    result = subprocess.run(
        [program, "session", db], input=stream, stdout=subprocess.PIPE, check=True
    )
    for command, line in zip(commands, result.stdout.splitlines(), strict=True):
        reply = json.loads(line)
        key = command["name"]
        require(reply["ok"] and reply["revision"] == 2, f"Date check failed for {key}")
        if command["op"] == "watch":
            require(reply["name"] == key, f"Wrong registered date question for {key}")
            continue
        report = reply["report"]
        (outcome,) = report["outcomes"]
        (finding,) = outcome["findings"]
        (witness,) = finding["witnesses"]
        values = expected[key]
        readings = report["interpretations"]
        reading = readings[f"Dates.{key}"]
        a, b = rows[key]["start_date"], rows[key]["end_date"]
        bindings = {"a": a, "b": b, **values}
        differences = [([b, a], values["offset"])]
        if "delta" in values:
            bindings["d"] = a if a == b else f"{a}..{b}"
            # Witnesses list a distinct calculation once, even when both
            # output variables use the same pair of point dates.
            if a != b:
                differences.append(([bindings["d"]] * 2, values["delta"]))
        require(
            report["revision"] == 2
            and not report["contradictions"]
            and not outcome["gaps"]
            and finding["holds"] == "certain"
            and not finding["denied"]
            and not finding["grounds_truncated"]
            and finding["values"] == values
            and finding["grounds"] == [[f"Dates.{key}", "Era", f"Read.{key}"]]
            and reading["agent"] == "Window"
            and reading["premises"] == [f"Read.{key}"]
            and len(reading["claims"]) == 1 + len(values)
            and readings[f"Read.{key}"]["traces"] == [key]
            and readings[f"Read.{key}"]["agent"] == "CsvReader"
            and readings["Era"]["assumed"]
            and readings["Era"]["agent"] == "Window"
            and witness["applications"]
            == [
                {
                    "at": "question",
                    "bindings": bindings,
                    "holds": "certain",
                    "within": [],
                }
            ]
            and witness["claims"]
            == [
                *[[f"Dates.{key}", i] for i in range(len(values) + 1)],
                ["Era", 0],
                ["Era", 1],
            ]
            and witness["calculations"]
            == [
                {
                    "at": "question",
                    "operation": "subtract",
                    "operands": operands,
                    "result": value,
                }
                for operands, value in differences
            ],
            f"Unexpected date evidence for {key}",
        )
    return {
        "points": points,
        "intervals": len(expected) - points - len(backwards),
        "reversed": backwards,
        "links_to_reversed": sum(r in backwards for _, r in pairs),
    }


YEAR_QUERY = "find ?i, ?r, ?y where ?r search_year ?y, ?i candidate ?r"
# Independent readings of the pinned date_string and archival_history fields.
TEXT_YEARS = {
    "R.1668": ("date_string", 1, 29, ("1166", "1167")),
    "R.1750": ("date_string", 0, 23, ("1167",)),
    "R.2604": ("archival_history", 61, 95, ("1179", "1180")),
}


def check_year_answers(
    report: dict, rows: dict[str, dict[str, str]], pairs: list[tuple[str, str]], at: int
) -> list[int]:
    """Independently enumerate register occurrences, candidate targets and year keys."""
    options = {}
    for r, (field, start, end, years) in TEXT_YEARS.items():
        excerpt = report["traces"][f"Passage.{r}"]
        require(
            excerpt["source"] == "R"
            and excerpt["kind"] == "wording"
            and excerpt["locator"]
            == f"record {r[2:]}, {field}, code points [{start},{end})"
            and excerpt["content"] == rows[r][field][start:end]
            and report["interpretations"][f"Reading.{r}"]["traces"] == [f"Passage.{r}"],
            f"Wrong source passage for {r}",
        )
        labels = ("start_date", "end_date")
        columns = dict.fromkeys(rows[r][f][:4] for f in labels)
        options[r] = {
            f"Columns.{r}": {
                year: [f for f in labels if rows[r][f][:4] == year] for year in columns
            },
            f"Reading.{r}": {year: ["uid", field] for year in years},
        }
        group = report["alternatives"][f"Index.{r}"]
        require(
            group["binds"]
            and group["exhaustive"]
            and group["agent"] == "YearIndex"
            and group["members"] == sorted(options[r]),
            f"Wrong indexing choice for {r}",
        )
    require(
        report["revision"] == at and not report["contradictions"],
        "Unexpected year revision or conflict",
    )
    if at == 4:
        del options["R.1750"]["Columns.R.1750"]
        (action,) = report["decisions"]
        require(
            action["verdict"] == "withdraw"
            and action["agent"] == "YearIndex"
            and action["about"] == "Columns.R.1750",
            "Wrong withdrawal",
        )
    else:
        require(not report["decisions"], "Unexpected decision about a year")
    expected = {
        tuple(
            sorted(
                member
                for r, member in zip(options, policy, strict=True)
                if len(options[r]) > 1
            )
        ): dict(zip(options, policy, strict=True))
        for policy in product(*options.values())
    }
    sizes = []
    interpretations = report["interpretations"]
    links = [(i, r) for i, r in pairs if r in options]
    for key in {key for pair in links for key in pair}:
        trace = report["traces"][key]
        require(
            trace["source"] == key[0]
            and trace["locator"] == f"record {key[2:]}"
            and json.loads(trace["content"]) == rows[key]
            and interpretations[f"Read.{key}"]["agent"] == "CsvReader",
            f"Changed year source {key}",
        )
    for outcome in report["outcomes"]:
        (picks,) = outcome["combinations"]
        policy = expected.pop(tuple(sorted(p["member"] for p in picks)))
        wanted = {(i, r, y) for i, r in links for y in options[r][policy[r]]}
        sizes.append(len(wanted))
        require(not outcome["gaps"], "Unexpected gap in the year index")
        for finding in outcome["findings"]:
            values = finding["values"]
            i, r, y = (values[k] for k in ("i", "r", "y"))
            wanted.remove((i, r, y))
            rule = policy[r]
            link = f"Link.{i}.{r}"
            source = f"Read.{r}"
            entry = f"Read.{i}"
            fields = options[r][rule]
            position = [rule, list(fields).index(y)]
            columns = [name for name, value in rows[r].items() if value.strip()]
            claims = [
                position,
                [link, 0],
                *[[source, columns.index(f) + 1] for f in fields[y]],
            ]
            (witness,) = finding["witnesses"]
            (application,) = witness["applications"]
            bindings = {}
            if rule.startswith("Reading."):
                bindings["wording"] = json.dumps(
                    rows[r][TEXT_YEARS[r][0]], ensure_ascii=False
                )
            require(
                finding["holds"] == "certain"
                and not finding["denied"]
                and not finding["grounds_truncated"]
                and finding["grounds"] == [sorted([link, entry, source, rule])]
                and sorted(witness["claims"]) == sorted(claims)
                and application["at"] == position
                and application["subject"] == r
                and application["property"] == "search_year"
                and application["value"] == y
                and application["bindings"] == bindings
                and application["holds"] == "certain"
                and not application["denied"]
                and interpretations[rule]["agent"] == "YearIndex"
                and interpretations[rule]["premises"] == [source]
                and interpretations[link]["agent"] == "CsvReader"
                and interpretations[link]["premises"] == [entry, source]
                and interpretations[entry]["traces"] == [i]
                and interpretations[source]["traces"] == [r],
                f"Wrong year evidence for {i}, {r}, {y} under {rule}",
            )
        require(not wanted, f"Missing year hits under {policy}")
    require(not expected, "Missing combinations of indexing policies")
    return sorted(sizes)


def check_year_study(
    program: Path,
    dated: Path,
    rows: dict[str, dict[str, str]],
    pairs: list[tuple[str, str]],
    reversed_rows: list[str],
) -> dict:
    require(
        set(reversed_rows) == TEXT_YEARS.keys(), "Review the scope of the year study"
    )
    case = (
        Path(__file__).resolve().parents[1]
        / "research-artefacts/cases/regesta-years.ivory"
    )
    subprocess.run(
        [program, "append", dated, case, "--at", "2"],
        stdout=subprocess.PIPE,
        check=True,
    )
    trial = dated.with_name("withdrawal.db")
    shutil.copyfile(dated, trial)
    questions = {
        "index": YEAR_QUERY,
        "entry": "find ?y where R.1750 search_year ?y",
        "other": "find ?y where R.1668 search_year ?y",
        "wording": "find ?t where R.1750 field_date_string ?t",
    }
    commands = [
        {"op": "watch", "name": name, "question": q} for name, q in questions.items()
    ]
    reports = [{"op": "report", "name": name} for name in questions]
    edit = 'on 2026-12-30\nwithdraw Columns.R.1750 by YearIndex because "Trial withdrawal"\ncommit "Test the effect on year searches"'
    commands.extend(
        [
            *reports,
            {"op": "append", "at": 3, "script": edit},
            *reports,
            {"op": "report", "name": "index", "at": 3},
        ]
    )
    stream = "".join(json.dumps(command) + "\n" for command in commands).encode()
    reply = subprocess.run(
        [program, "session", trial], input=stream, stdout=subprocess.PIPE, check=True
    )
    observed = {}
    for command, line in zip(commands, reply.stdout.splitlines(), strict=True):
        result = json.loads(line)
        require(result["ok"], result.get("error", "Year study failed"))
        if command["op"] == "append":
            require(
                result["changed"] == result["recomputed"] == ["entry", "index"]
                and not result["uncertain_grounds"],
                "Wrong year impact",
            )
        elif command["op"] == "report":
            name = command["name"]
            report = result["report"]
            require(
                result["name"] == name and report["question"] == questions[name],
                "Wrong year question",
            )
            if "at" in command:
                require(report == observed[3, "index"], "Earlier year report changed")
            else:
                observed[result["revision"], name] = report
    for name in ("other", "wording"):
        require(
            observed[3, name]["outcomes"] == observed[4, name]["outcomes"],
            f"Withdrawal changed {name}",
        )
    (wording,) = observed[3, "wording"]["outcomes"][0]["findings"]
    require(
        wording["values"]
        == {"t": json.dumps(rows["R.1750"]["date_string"], ensure_ascii=False)},
        "Wrong literal date",
    )
    # Reopen the edited copy and reproduce the original competing readings.
    saved = trial.with_suffix(".json")
    saved.write_text(
        json.dumps(observed[3, "index"], ensure_ascii=False), encoding="utf-8"
    )
    subprocess.run(
        [program, "reproduce", trial, saved], check=True, stdout=subprocess.PIPE
    )
    subprocess.run([program, "verify", dated], check=True, stdout=subprocess.PIPE)
    return {
        "before": check_year_answers(observed[3, "index"], rows, pairs, 3),
        "after_trial_withdrawal": check_year_answers(
            observed[4, "index"], rows, pairs, 4
        ),
    }


ROLE_QUERY = "find ?r, ?w, ?k where ?w indexed_zeuge ?r, ?k indexed_rekogneszent ?r"
ROLE_QUESTIONS = {
    "joint": ROLE_QUERY,
    "same": "find ?r, ?w where ?w indexed_zeuge ?r, ?w indexed_rekogneszent ?r",
    "names": ROLE_QUERY + ", ?w != ?k",
    "ids": ROLE_QUERY + ", ?w field_id ?a, ?k field_id ?b, ?a != ?b",
    "recognition": "find ?k, ?r, ?t where ?k indexed_rekogneszent ?r, ?k field_type ?t",
    "witnesses": "find ?w, ?r, ?t where ?w indexed_zeuge ?r, ?w field_type ?t",
}
TRIAL_PAIR = ("I.2330", "R.210")
SINGLE_ROLE = {"witnesses": "w", "recognition": "k"}


def check_role_evidence(
    finding: dict,
    report: dict,
    rows: dict[str, dict[str, str]],
    labels: dict[str, list[str]],
    name: str,
    rules: tuple[str, ...],
) -> None:
    values = finding["values"]
    r = values["r"]
    claims = set()
    applications = []
    interpretations = report["interpretations"]
    for rule in rules:
        role = "zeuge" if rule.endswith("Witness") else "rekogneszent"
        i = values["w" if role == "zeuge" or name == "same" else "k"]
        link = f"Link.{i}.{r}"
        position = labels[rule].index(rows[i]["role"])
        claims.update([(rule, position), (link, 0)])
        # Claim zero records the source. Nonempty columns follow in CSV order.
        columns = [key for key, value in rows[i].items() if value.strip()]
        fields = ["role"]
        if name == "ids":
            fields.append("id")
        if name in SINGLE_ROLE:
            fields.append("type")
        for field in fields:
            column = columns.index(field) + 1
            claims.add((f"Read.{i}", column))
            text = f"{i} field_{field} {json.dumps(rows[i][field], ensure_ascii=False)}"
            require(
                interpretations[f"Read.{i}"]["claims"][column]
                == {"kind": "statement", "text": text},
                f"Wrong {field} statement for {i}",
            )
        applications.append(
            {
                "at": [rule, position],
                "bindings": {"i": i, "r": r},
                "subject": i,
                "property": f"indexed_{role}",
                "value": r,
                "denied": False,
                "holds": "certain",
                "within": [],
            }
        )
        require(
            interpretations[link]["agent"] == "CsvReader"
            and interpretations[link]["claims"]
            == [{"kind": "statement", "text": f"{i} candidate {r}"}]
            and interpretations[link]["premises"] == [f"Read.{i}", f"Read.{r}"],
            f"Wrong link for {i}, {r}",
        )
        for key in (i, r):
            trace = report["traces"][key]
            require(
                trace["source"] == key[0]
                and trace["locator"] == f"record {key[2:]}"
                and json.loads(trace["content"]) == rows[key]
                and interpretations[f"Read.{key}"]["agent"] == "CsvReader"
                and interpretations[f"Read.{key}"]["traces"] == [key],
                f"Wrong source for {key}",
            )
    if name == "ids":
        bindings = dict(
            values,
            a=json.dumps(rows[values["w"]]["id"]),
            b=json.dumps(rows[values["k"]]["id"]),
        )
        applications.append(
            {"at": "question", "bindings": bindings, "holds": "certain", "within": []}
        )
    (proof,) = finding["witnesses"]
    grounds = {key for key, _ in claims} | {f"Read.{r}"}
    require(
        finding["holds"] == ("possible" if name == "names" else "certain")
        and not finding["within"]
        and not proof["reported"]
        and not finding["denied"]
        and not finding["grounds_truncated"]
        and not finding["by_combination"]
        and finding["grounds"] == [sorted(grounds)]
        and sorted(map(tuple, proof["claims"])) == sorted(claims)
        and proof["applications"] == applications,
        f"Wrong role evidence for {name} {rules} {values}",
    )


def check_role_answer(
    report: dict,
    rows: dict[str, dict[str, str]],
    pairs: list[tuple[str, str]],
    name: str,
    at: int,
) -> dict:
    """Compare every occurrence and its evidence with the independently split CSV."""
    operations = ["statement"] * (4 if name == "ids" else 2)
    if name in ("ids", "names"):
        operations.append("comparison")
    require(
        report["revision"] == at
        and report["question"] == ROLE_QUESTIONS[name]
        and report["operations"] == operations
        and report["view"] == {"kind": "open", "agent": None, "without": []}
        and not report["search"]["limit_reached"]
        and report["agents"]["CsvReader"]["kind"] == "machine"
        and not report["contradictions"]
        and report["agents"]["RoleIndex"]["kind"] == "machine",
        f"Unexpected role report for {name}",
    )
    if at == 5:
        (action,) = report["decisions"]
        require(
            action["verdict"] == "withdraw"
            and action["agent"] == "CsvReader"
            and action["about"] == "Link." + ".".join(TRIAL_PAIR),
            "Wrong trial link",
        )
    else:
        require(not report["decisions"], "Unexpected role decision")
    labels = {}
    matches = {}
    choices = {}
    for kind, token, variable in [
        ("Witness", "zeuge", "w"),
        ("Recognition", "rekogneszent", "k"),
    ]:
        if name in SINGLE_ROLE and variable != SINGLE_ROLE[name]:
            continue
        members = ["Exact" + kind, "Token" + kind]
        choices[kind + "Policy"] = members
        group = report["alternatives"][kind + "Policy"]
        require(
            group["agent"] == "RoleIndex"
            and group["binds"]
            and group["exhaustive"]
            and group["members"] == members,
            f"Wrong alternatives for {kind}",
        )
        fields = sorted(
            {
                row["role"]
                for key, row in rows.items()
                if key.startswith("I.") and token in row["role"].split()
            }
        )
        for rule in members:
            index = defaultdict(set)
            for i, r in pairs:
                if at == 5 and (i, r) == TRIAL_PAIR:
                    continue
                field = rows[i]["role"]
                if token in (field.split() if rule.startswith("Token") else [field]):
                    index[r].add(i)
            matches[rule] = index
            labels[rule] = [token] if rule.startswith("Exact") else fields
            reading = report["interpretations"][rule]
            require(
                reading["assumed"]
                and reading["agent"] == "RoleIndex"
                and reading["claims"]
                == [
                    {
                        "kind": "rule",
                        "operations": ["statement", "statement"],
                        "text": f'?i indexed_{token} ?r if ?i field_role "{label}", ?i candidate ?r',
                    }
                    for label in labels[rule]
                ],
                f"Wrong vocabulary for {rule}",
            )
    require(report["alternatives"].keys() == choices.keys(), "Unexpected role choice")
    policies = {tuple(sorted(p)): p for p in product(*choices.values())}
    counts = {}
    for outcome in report["outcomes"]:
        require(
            not outcome["gaps"]
            and outcome["combinations"]
            and outcome["under"] == outcome["combinations"],
            "Incomplete role outcome",
        )
        for picks in outcome["combinations"]:
            rules = policies.pop(tuple(sorted(p["member"] for p in picks)))
            if name in SINGLE_ROLE:
                (rule,) = rules
                wanted = {
                    (r, k, json.dumps(rows[k]["type"]))
                    for r, entries in matches[rule].items()
                    for k in entries
                }
                columns = ("r", SINGLE_ROLE[name], "t")
            else:
                witnesses, recognition = (matches[rule] for rule in rules)
                columns = ("r", "w") if name == "same" else ("r", "w", "k")
                wanted = set()
                for r in witnesses.keys() & recognition.keys():
                    for w, k in product(witnesses[r], recognition[r]):
                        if name == "same":
                            if w == k:
                                wanted.add((r, w))
                        elif name == "ids" and rows[w]["id"] == rows[k]["id"]:
                            continue
                        elif name != "names" or w != k:
                            wanted.add((r, w, k))
            counts["+".join(rules)] = {
                "hits": len(wanted),
                "regesta": len({v[0] for v in wanted}),
            }
            for finding in outcome["findings"]:
                values = finding["values"]
                require(set(values) == set(columns), "Wrong role projection")
                wanted.remove(tuple(values[key] for key in columns))
                check_role_evidence(finding, report, rows, labels, name, rules)
            require(not wanted, f"Missing {name} findings under {rules}")
    require(not policies, f"Missing {name} combinations")
    return counts


def check_roles(
    program: Path,
    dated: Path,
    rows: dict[str, dict[str, str]],
    pairs: list[tuple[str, str]],
) -> dict:
    trial = dated.with_name("roles.db")
    shutil.copyfile(dated, trial)
    case = (
        Path(__file__).resolve().parents[1]
        / "research-artefacts/cases/regesta-roles.ivory"
    )
    subprocess.run(
        [program, "append", trial, case, "--at", "3"],
        check=True,
        stdout=subprocess.PIPE,
    )
    i, r = TRIAL_PAIR
    questions = dict(ROLE_QUESTIONS, wording=f"find ?label where {i} field_role ?label")
    commands = [
        {"op": "watch", "name": name, "question": q} for name, q in questions.items()
    ]
    reports = [{"op": "report", "name": name} for name in questions]
    link = "Link." + ".".join(TRIAL_PAIR)
    edit = (
        "on 2026-12-30\nwithdraw "
        + link
        + ' by CsvReader because "Trial exclusion of a candidate link"\ncommit "Check both roles after a link withdrawal"'
    )
    commands.extend([*reports, {"op": "append", "at": 4, "script": edit}, *reports])
    stream = "".join(json.dumps(command) + "\n" for command in commands).encode()
    reply = subprocess.run(
        [program, "session", trial], input=stream, stdout=subprocess.PIPE, check=True
    )
    counts = {"before": {}, "after_trial_withdrawal": {}}
    previous = {}
    at = 4
    saved = trial.with_suffix(".json")
    for command, line in zip(commands, reply.stdout.splitlines(), strict=True):
        result = json.loads(line)
        require(result["ok"], result.get("error", "Role study failed"))
        if command["op"] == "append":
            at = 5
            require(
                result["revision"] == at
                and not result["uncertain_grounds"]
                and result["changed"] == sorted(ROLE_QUESTIONS),
                "Wrong role revision",
            )
        elif command["op"] == "report":
            name = command["name"]
            report = result["report"]
            require(
                result["name"] == name
                and report["revision"] == at
                and report["question"] == questions[name],
                "Wrong role question",
            )
            if name in ("wording", "names", "ids"):
                relevant = set(report["relevant"])
                if at == 4:
                    previous[name] = (report["outcomes"], relevant)
                else:
                    outcomes, before = previous[name]
                    removed = (
                        set() if name == "wording" else {link, f"Read.{i}", f"Read.{r}"}
                    )
                    require(
                        report["outcomes"] == outcomes
                        and removed <= before
                        and relevant == before - removed,
                        f"Wrong impact on {name}",
                    )
            if name == "wording":
                (outcome,) = report["outcomes"]
                (hit,) = outcome["findings"]
                require(
                    hit["values"] == {"label": json.dumps(rows[i]["role"])}
                    and hit["grounds"] == [[f"Read.{i}"]]
                    and hit["holds"] == "certain"
                    and not hit["denied"]
                    and json.loads(report["traces"][i]["content"]) == rows[i],
                    f"Lost original register occurrence {i}",
                )
                continue
            phase = "before" if at == 4 else "after_trial_withdrawal"
            counts[phase][name] = check_role_answer(report, rows, pairs, name, at)
            if name == "joint":
                if at == 4:
                    saved.write_text(
                        json.dumps(report, ensure_ascii=False), encoding="utf-8"
                    )
                whole = json.loads(
                    subprocess.check_output(
                        [
                            program,
                            "ask",
                            trial,
                            ROLE_QUERY,
                            "--at",
                            str(at),
                            "--everything",
                            "--json",
                        ]
                    )
                )
                require(
                    report["evaluation"] == "selection"
                    and whole["evaluation"] == "whole"
                    and whole
                    == dict(report, evaluation="whole", effort=whole["effort"]),
                    f"Role evidence differs in the whole database at revision {at}",
                )
    subprocess.run(
        [program, "reproduce", trial, saved], check=True, stdout=subprocess.PIPE
    )
    return counts


def run(args: argparse.Namespace, work: Path) -> dict:
    rows, pairs = reference(args.sources)
    program = args.ivory.resolve()
    data = work / "delivery.ivory"
    db = work / "native.db"
    revision = work / "revision.ivory"
    times = {}

    def measure(name: str, *command: str | Path, stream: bytes | None = None) -> bytes:
        start = perf_counter()
        result = subprocess.run(
            command, input=stream, stdout=subprocess.PIPE, check=True
        )
        times[name] = round(perf_counter() - start, 3)
        print(f"[OK] {name} {times[name]} s", file=sys.stderr, flush=True)
        return result.stdout

    def withdraw(at: int, remove: list[tuple[str, str]]) -> dict:
        # Compare the impact on every ambiguous row, an unambiguous row,
        # the wording of each, and a conclusion with two possible grounds.
        commands = [
            {"op": "watch", "name": name, "question": q, "by": "Experiment"}
            for name, q in watches.items()
        ]
        commands.extend({"op": "report", "name": name} for name in watches)
        body = ["on 2026-12-30"]
        body.extend(
            f'withdraw Link.{i}.{r} by CsvReader because "Counterfactual test"'
            for i, r in remove
        )
        body.append('commit "Simulated withdrawal"')
        commands.append({"op": "append", "at": at, "script": "\n".join(body)})
        commands.extend({"op": "report", "name": name} for name in watches)
        stream = "".join(json.dumps(command) + "\n" for command in commands).encode()
        replies = measure(
            f"session_at_{at}", program, "session", db, stream=stream
        ).splitlines()
        previous = {}
        derived = None
        affected = {i for i, _ in remove}
        expected = sorted(["derived", *(i for i in watched_rows if i in affected)])
        for request, line in zip(commands, replies, strict=True):
            reply = json.loads(line)
            require(reply["ok"], reply.get("error", "Session failed"))
            if request["op"] == "append":
                require(
                    reply["revision"] == at + 1
                    and reply["uncertain_grounds"] == []
                    and reply["rechecked"] == []
                    and reply["recomputed"] == reply["changed"] == expected,
                    f"Unexpected changes at {at}",
                )
            elif request["op"] == "report":
                name = request["name"]
                result = reply["report"]
                if name not in previous:
                    require(result["revision"] == at, "Missing initial revision")
                    previous[name] = result
                else:
                    require(result["revision"] == at + 1, f"Wrong revision for {name}")
                    if name not in expected:
                        require(
                            result == {**previous[name], "revision": at + 1},
                            f"Independent report changed for {name}",
                        )
                    elif name != "derived":
                        actual = [
                            f["values"]["r"] for f in result["outcomes"][0]["findings"]
                        ]
                        targets = [r for i, r in kept if i == name] if at == 2 else []
                        require(actual == targets, f"Wrong targets for {name}")
                    else:
                        derived = result
        if derived is None:
            raise ValueError("Missing updated citation")
        return derived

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
    positions = import_positions(rows, pairs)
    check_traces(traces, rows, positions)
    original = measure("pairs", program, "ask", db, PAIRS)
    check_pairs(original, pairs)
    require(
        measure("whole_collection", program, "ask", db, PAIRS, "--everything")
        == original,
        "Selection differs",
    )
    # Keep the date experiment and hypothetical denials separate from withdrawals.
    dated = work / "dates.db"
    shutil.copyfile(db, dated)
    dates = check_dates(program, dated, rows, pairs)
    print(f"[OK] structured dates {dates}", file=sys.stderr, flush=True)
    year_keys = check_year_study(program, dated, rows, pairs, dates["reversed"])
    print(f"[OK] year searches {year_keys}", file=sys.stderr, flush=True)
    roles = check_roles(program, dated, rows, pairs)
    print(f"[OK] role searches {roles}", file=sys.stderr, flush=True)
    challenged = work / "challenged.db"
    shutil.copyfile(db, challenged)
    challenges = check_contradictions(program, challenged, rows, pairs)
    print(f"[OK] {challenges} challenged links checked", file=sys.stderr, flush=True)
    # Keep the original revision for the separate citation experiment.
    register = work / "register.db"
    shutil.copyfile(db, register)
    dropped = [pair for pair in pairs if rows[pair[1]]["uid"] == "134544"]
    require(
        len({i for i, _ in dropped}) == len(dropped) == 12, "Unexpected reference paths"
    )
    register_questions = check_register(
        program, register, rows, pairs, positions, dropped
    )
    print(
        f"[OK] {register_questions} register questions checked live and after restart",
        file=sys.stderr,
        flush=True,
    )
    reverse_questions = {}
    parallel, crossed = split_links(rows, pairs)
    for name, removed in (("parallel", crossed), ("crossed", parallel)):
        trial = work / f"{name}.db"
        shutil.copyfile(db, trial)
        reverse_questions[name] = check_register(
            program, trial, rows, pairs, positions, removed, assignment=name
        )
        print(
            f"[OK] {reverse_questions[name]} reverse questions checked for {name} assignment and restart",
            file=sys.stderr,
            flush=True,
        )
    require(reverse_questions.keys() == {"parallel", "crossed"}, "Missing assignment")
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
    kept = [pair for pair in pairs if rows[pair[1]]["uid"] != "134544"]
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
    watched_rows = sorted(
        {i for i, _ in dropped}
        | {next(i for i, r in kept if rows[r]["uid"] != "134545")}
    )
    watches = {i: f"find ?r where {i} candidate ?r" for i in watched_rows}
    watches.update(
        {
            f"wording.{i}": f"find ?n where {i} field_regestaIdentifier ?n"
            for i in watched_rows
        }
    )
    watches["derived"] = QUESTION
    revision_three = withdraw(2, dropped)
    require(
        revision_three
        == json.loads(
            measure(
                "fresh_three",
                program,
                "ask",
                db,
                QUESTION,
                "--json",
                "--by",
                "Experiment",
            )
        ),
        "Kept and fresh citation differ",
    )
    diff = json.loads(measure("same_value", program, "compare", db, "2", "3", QUESTION))
    require(
        diff["changes"]["findings"] is False and diff["changes"]["supports"] is True,
        "Support change lost",
    )
    for key, links in (("before", pairs), ("after", kept)):
        snapshot = diff[key]
        [outcome] = snapshot["outcomes"]
        [finding] = outcome["findings"]
        check_witnesses(finding, rows, "I.4966", "identifier")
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
    revision_four = withdraw(3, kept)
    require(
        revision_four
        == json.loads(
            measure(
                "fresh_four",
                program,
                "ask",
                db,
                QUESTION,
                "--json",
                "--by",
                "Experiment",
            )
        ),
        "Kept and fresh empty results differ",
    )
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
        "date_checks": dates,
        "year_searches": year_keys,
        "role_searches": roles,
        "candidate_pairs": len(pairs),
        "unmatched_regesta": len(
            {k for k in rows if k.startswith("R.")} - {r for _, r in pairs}
        ),
        "pairs_after_first_withdrawal": len(kept),
        "watched_questions": len(watches),
        "register_questions": register_questions,
        "reverse_questions": reverse_questions,
        "challenged_links": challenges,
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
    parser.add_argument(
        "--keep-year-study",
        type=Path,
        metavar="DATABASE",
        help="Keep the verified database at revision 3 with all year choices open",
    )
    args = parser.parse_args()
    try:
        study = args.keep_year_study
        if args.report and study and args.report.resolve() == study.resolve():
            raise ValueError("Use separate paths for the database and report")
        for output in (args.report, study):
            if output and (output.exists() or output.is_symlink()):
                raise FileExistsError(output)
        with tempfile.TemporaryDirectory(dir=study.parent if study else None) as work:
            result = json.dumps(run(args, Path(work)), indent=2)
            if study:
                # The verified file is on the same volume. Never replace an
                # existing database, even if it appeared during the checks.
                study.hardlink_to(Path(work) / "dates.db")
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
