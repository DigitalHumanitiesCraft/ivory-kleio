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
import shutil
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
    finding: dict, rows: dict[str, dict[str, str]], i: str, field: str
) -> None:
    # Each extraction begins with source membership. CSV field positions count
    # nonblank columns in header order. A link presupposes two entire readings,
    # but a lookup uses just its own statement and the requested target field.
    for grounds, witness in zip(finding["grounds"], finding["witnesses"], strict=True):
        [link] = [name for name in grounds if name.startswith("Link.")]
        r = link.removeprefix(f"Link.{i}.")
        columns = [key for key, value in rows[r].items() if value.strip()]
        claims = [[link, 0], [f"Read.{r}", 1 + columns.index(field)]]
        value = json.dumps(rows[r][field], ensure_ascii=False)
        application = {
            "at": "question",
            "bindings": {"r": r, "x": value},
            "within": [],
            "holds": "certain",
        }
        if field == "identifier":
            claims.insert(1, ["Match", 0])
            application.update(
                at=["Match", 0],
                bindings={"r": r, "n": value},
                subject=i,
                property="matched_citation",
                value=value,
                denied=False,
            )
        require(
            witness
            == {"claims": claims, "reported": [], "applications": [application]},
            f"Wrong witness for {i}, {field}",
        )


def check_register(
    program: Path,
    db: Path,
    rows: dict[str, dict[str, str]],
    pairs: list[tuple[str, str]],
    positions: dict[str, int],
) -> int:
    """Compare locality and date reports for every row after a disputed link changes."""
    targets: dict[str, list[str]] = defaultdict(list)
    for i, r in pairs:
        targets[i].append(r)
    dropped = [(i, r) for i, r in pairs if rows[r]["uid"] == "134544"]
    ambiguous = {i for i, _ in dropped}
    require(len(ambiguous) == len(dropped) == 12, "Unexpected reference paths")
    questions = {
        f"{i}.{field}": (i, field)
        for i in rows
        if i.startswith("I.")
        for field in ("locality_string", "date_string")
    }
    expected = sorted(name for name, (i, _) in questions.items() if i in ambiguous)
    script = ["on 2026-12-30"]
    script.extend(
        f'withdraw Link.{i}.{r} by CsvReader because "Compare two questions"'
        for i, r in dropped
    )
    script.append('commit "Compare answers across the register"')

    def check_fields(report: dict, i: str, field: str, at: int) -> None:
        # A withdrawn link remains part of the history of the question.
        traces = {i, *targets[i]}
        sections = {
            "agents": {"CsvReader"},
            "sources": {"I", "R"},
            "traces": traces,
            "interpretations": {f"Read.{key}" for key in traces}
            | {f"Link.{i}.{r}" for r in targets[i]},
        }
        for section, keys in sections.items():
            require(
                report[section].keys() == keys,
                f"Wrong {section} for {i} {field} at {at}",
            )
            for key, record in report[section].items():
                require(
                    record["recorded_at"]
                    == {"revision": 1, "position": positions[key]},
                    f"Wrong location for {key} in {i} {field} at {at}",
                )
        decisions = [
            {
                "about": f"Link.{i}.{r}",
                "agent": "CsvReader",
                "verdict": "withdraw",
                "decided_on": "2026-12-30",
                "grounds": "Compare two questions",
                "recorded_at": {"revision": 2, "position": pos},
            }
            for pos, (index, r) in enumerate(dropped)
            if at == 2 and index == i
        ]
        require(report["decisions"] == decisions, f"Wrong withdrawals for {i} at {at}")
        wanted = defaultdict(list)
        for r in targets[i]:
            value = rows[r][field]
            if value.strip() and (at == 1 or (i, r) not in dropped):
                wanted[json.dumps(value, ensure_ascii=False)].append(
                    sorted([f"Link.{i}.{r}", f"Read.{i}", f"Read.{r}"])
                )
        [outcome] = report["outcomes"]
        findings = outcome["findings"]
        for finding in findings:
            require(
                finding["holds"] == "certain" and finding["denied"] is False,
                f"Expected a positive assertion for {i} {field} at {at}",
            )
            check_witnesses(finding, rows, i, field)
        actual = {v["values"]["x"]: sorted(v["grounds"]) for v in findings}
        require(
            len(actual) == len(findings)
            and actual == wanted
            and not any(v["grounds_truncated"] for v in findings),
            f"Wrong {field} or grounds for {i}",
        )

    # Stream the reports. Holding both revisions in memory duplicates the source
    # text at every reference. Only a digest of each initial report is needed.
    before = {}
    changed = []
    current = hashlib.sha256()
    with tempfile.TemporaryFile() as requests:

        def send(**command: object) -> None:
            requests.write((json.dumps(command) + "\n").encode())

        for name, (i, field) in questions.items():
            send(
                op="watch",
                name=name,
                question=f"find ?x where {i} candidate ?r, ?r field_{field} ?x",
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
                for name, (i, field) in questions.items():
                    reply = receive(revision)
                    require(reply["name"] == name, f"Wrong reply for {name}")
                    report = reply["report"]
                    require(
                        report.pop("revision") == revision, f"Stale report for {name}"
                    )
                    check_fields(report, i, field, revision)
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
    # Keep hypothetical denials separate from the withdrawals below.
    challenged = work / "challenged.db"
    shutil.copyfile(db, challenged)
    challenges = check_contradictions(program, challenged, rows, pairs)
    print(f"[OK] {challenges} challenged links checked", file=sys.stderr, flush=True)
    # Keep the original revision for the separate citation experiment.
    register = work / "register.db"
    shutil.copyfile(db, register)
    register_questions = check_register(program, register, rows, pairs, positions)
    print(
        f"[OK] {register_questions} register questions checked live and after restart",
        file=sys.stderr,
        flush=True,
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
        "candidate_pairs": len(pairs),
        "unmatched_regesta": len(
            {k for k in rows if k.startswith("R.")} - {r for _, r in pairs}
        ),
        "pairs_after_first_withdrawal": len(kept),
        "watched_questions": len(watches),
        "register_questions": register_questions,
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
