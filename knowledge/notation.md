---
title: Notation
project:
  name: Ivory KLEIO
  repository: https://github.com/DigitalHumanitiesCraft/ivory-kleio
method:
  name: Promptotyping
  url: https://lisa.gerda-henkel-stiftung.de/digitale_geschichte_pollin
template:
  name: Specification template
  version: "0.3"
  url: https://dhcraft.org/Promptotyping/templates/specification.md
status: draft
language: en
created: 2026-12-27
updated: 2026-12-30
related: [core-model, testing, architecture]
---

# Notation

Records and questions are written as plain text. A script such as [the dating of a fire](../cases/quantities-3-fire.ivory) holds the records of a case, its questions and the answers expected for them. `ivory check SCRIPT` stores the records in memory, asks the questions and compares. `ivory load SCRIPT DATABASE` creates a database file from the records, and `ivory ask DATABASE "find ..."` asks a single question, with `--at` at an earlier revision, with `--as` in the view of an agent, and with `--without` as if an interpretation did not exist.

`ivory log DATABASE` lists the revisions. `ivory claims DATABASE --about NAME` finds statements, and also takes a property and a value. `ivory uses DATABASE RECORD` lists what rests on a record, and `ivory why DATABASE INTERPRETATION` on what an interpretation rests. `ivory export DATABASE` writes all records in this notation, and `ivory verify DATABASE` checks the file. With `--effort`, `ask` also shows how much was looked at. With `--everything` it evaluates the whole database without the [selection](engine-architecture.md#selection). A query over most records may cost less this way. The [core model](core-model.md) defines what the records mean.

A line at the margin opens an entry. Indented lines belong to it. A line that ends in a comma, an opening bracket, `if` or `where` continues on the next line. `#` begins a comment.

## Inspect and revise a result

The [CSV reader](../scripts/csv_to_ivory.py) prepares one script for a delivery. Pass `--source NAME FILE` for each input and `--on YYYY-MM-DD` for the extraction. Input is UTF-8 CSV with a header of distinct letters, digits or underscores per field name. Use `--escape-backslash` only for that dialect. Within the database, `NAME.2` identifies the first data record. Across deliveries check the source hash and the logical record number together. The header counts as record one. The trace preserves decoded fields including blanks as JSON. Retain the original file for its byte representation.

The machine interpretation `Read.NAME.2` asserts membership and exposes each nonblank value as text under `field_COLUMN`. The optional `--link I column R lookup` produces one separately withdrawable `candidate` per exact match of nonblank values. Both readings are premises. Equal strings alone give no authority to adopt a reference. The [delivery check](testing.md#complete-delivery) exercises this path.

| Command | Meaning |
|---|---|
| `ivory traces DB [--at N]` | One JSON line per source occurrence with its `revision` and zero-based `position` in commit order, even after every identification has been withdrawn. |
| `ivory ask DB QUESTION --json [--by AGENT]` | A report under the same options as a text query. The declared requester must exist at the revision. Omit it for an unknown requester. The perspective selected by `--as` is independent. |
| `ivory reproduce DB REPORT` | Read a saved JSON answer or query refusal, repeat its request and check every field. A different version, changed evidence or different effort can fail this strict check. |
| `ivory explain DB REPORT [--match VARIABLE VALUE]...` | Reproduce a version 8 answer and [follow its derivations](#explain-a-saved-finding). |
| `ivory append DB SCRIPT --at N` | Add one commit to the current revision N. Refuse stale input, questions or multiple commits. |
| `ivory compare DB FROM TO QUESTION [--as AGENT]` | Evaluate twice. Return both reports and the differences described below. |
| `ivory impact DB QUESTION [--at N] [--as AGENT]` | Add either `--to M` for another revision or one or more `--without ID` options for a preview. [Inspect individual findings](#inspect-individual-changes). |

Read each finding's `grounds` as alternatives. All interpretation IDs within one set are needed together. Follow their premises, traces, assumptions and agents. For a merged outcome, `by_combination[i]` records the grounds under `combinations[i]`. A single combination uses the finding's own grounds. `grounds_truncated` flags a shortened list. Reported speech can be queried without anyone endorsing its content. A bare reported statement has no attributed speaker in the record.

In a comparison, `findings` tests the union of answers. For findings present on both sides, `supports` compares the displayed grounds and `conditional_supports` their assignment to combinations. A matching truncated prefix gives `null` if no other difference settles the comparison. `alternatives` compares the combinations and their outcomes, `choice_records` the choices and releases shown in the reports. Gaps, conflicts and relevant interpretations have separate fields. A refused side makes substantive comparisons unavailable. A query refusal has exit code 2 and a JSON reason in JSON mode. File and command errors go to standard error.

### Inspect individual changes

`impact` runs the same question twice in the same perspective. The default starting revision is the latest. A preview sets the named interpretations aside together at the starting revision. Neither form adds a revision. Opening a database still takes the usual lock and writes the confirmed header, including recovery when necessary. A refused question on either side stops the comparison.

Each distinct finding counts once across all surviving combinations. Its identity includes bindings, certainty, denial and context. A lost finding no longer occurs in any surviving combination. A retained one can now depend on different interpretations. The list shows losses, gains and retained findings with different displayed grounds or incomplete lists. The two counts within retained findings can overlap.

Each bracketed list names interpretations needed together. Separate lists are alternative grounds. An empty list means no interpretation was needed. The program pools these sets across combinations, using each branch's own evidence even when its outcome was merged. `[truncated]` means at least one branch omitted further grounds. Equal displayed sets then leave equality of the full sets open.

Changes in the conditions under which a finding holds, or in the derivation within a set, can disappear in this summary. The side counts and notices identify excluded combinations, gaps and refused sums. Inspect each side with `ask --json` for the actual combinations, witnesses, sources and agents. Use `compare` for the full revision comparison.

### One amount per reference

The [Stagville case](../cases/basic-money.ivory) asks whether the amounts in the descriptions and the columns can all enter one total. The researcher specifies what each entry records.

```
find ?n where ?n := sum ?x amount of (?x part_of ?column) once per records
find ?n where ?n := sum ?x dollars of (?x part_of ?column) once per records
```

Use `once per` after a single sum in a question. The conditions in parentheses determine membership. The named relation links each entry to a thing. A missing or ambiguous link leaves the entry in the question with an `unresolved_reference` gap. If two targets may be the same, the sum remains open. Two entries referring to the same purchase require a choice of valuation. The engine cannot silently pick one.

An outcome with `refusal.kind` equal to `unsafe_sum` gives the reasons for that reading. Each cause names the pair and its target or the incompatible units and their operands, with grounds and witnesses. Other readings can still yield a value. The command succeeds even when every reading refuses the sum. A misspelled relation unknown to the database refuses the entire question.

The comparison reports a change of causes under their respective combinations in `refusal`. For a retained cause, compare `supports`, `conditional_supports` and `witnesses` separately. Equal shortened lists can leave support changes undecided. In a case file, `because` after a refused sum requires the named set of grounds for every cause.

### Inspect year searches

The [Regesta study](testing.md#register-searches-by-year) retains the original CSV readings and register links at revision 1. Revision 2 adds an experimental calendar and the endpoint readings. At revision 3 the [case](../research-artefacts/cases/regesta-years.ivory) adds search years for the three regesta with reversed endpoints. Use it with the pinned delivery only. The cases below ask about the two ways to index one regest and their effect on the register.

```sh
ivory ask DATABASE "find ?t where R.1750 field_date_string ?t" --at 1
ivory ask DATABASE "find ?y where R.1750 search_year ?y" --json
ivory ask DATABASE "find ?i, ?r, ?y where ?r search_year ?y, ?i candidate ?r" --json
ivory ask DATABASE "find ?i, ?r, ?y where ?r search_year ?y, ?i candidate ?r" --without Columns.R.1750 --json
ivory impact DATABASE "find ?i, ?r, ?y where ?r search_year ?y, ?i candidate ?r" --at 3 --without Columns.R.1750
```

In the last question, the 1177 key disappears. Follow the remaining 1167 findings for R.1750 through `Reading.R.1750` to `Passage.R.1750` and the complete row. A year is a retrieval key under the selected policy. Several keys can lead to the same occurrence. The preview leaves the choices open. An empty answer outside the three regesta says nothing about their dates.

For the [trial withdrawal](journal.md#2026-12-30-individual-findings-after-a-withdrawal) on a copy, replace `--without Columns.R.1750` in the last command with `--to 4`. Look for I.6525 at both years. I.6512 has the same printed register ID and refers to a different regest. Its grounds stay the same.

### Inspect register roles

Use a fresh copy of the [year study](testing.md#register-searches-by-year) at revision 3 as `COPY`. Leave the original closed. The [role case](../research-artefacts/cases/regesta-roles.ivory) compares a whole field with a token in that field, independently for `zeuge` and `rekogneszent`. Its rules list the spellings found in the pinned register.

```sh
ivory append COPY research-artefacts/cases/regesta-roles.ivory --at 3
ivory ask COPY "find ?r, ?w, ?k where ?w indexed_zeuge ?r, ?k indexed_rekogneszent ?r" --json > roles.json
ivory explain COPY roles.json --match r R.210
ivory impact COPY "find ?r, ?w, ?k where ?w indexed_zeuge ?r, ?k indexed_rekogneszent ?r" --at 4 --without Link.I.2330.R.210
```

In the explanation for RI IV,2,1 n. 208, both `?w` and `?k` bind to I.2330. The entry reads `zeuge rekogneszent`. Two rules apply, both citing the same role field and the same candidate link. The preview sets the link aside. The entry remains readable through `find ?label where I.2330 field_role ?label`.

The [register checks](testing.md#register-searches-by-role) distinguish three questions. Repeating `?w` in both conditions asks whether the same name satisfies both. Adding `?w != ?k` tests whether two names denote different things. That can remain possible. Adding `?w field_id ?a, ?k field_id ?b, ?a != ?b` compares the two ID strings. Neither test establishes who acted in the past.

### Explain a saved finding

The [year search](#inspect-year-searches) gives two reasons for retrieving I.6525 under 1167. Save the original question with all its results. Select a finding for inspection after reproducing that report.

```sh
ivory ask DATABASE "find ?i, ?r, ?y where ?r search_year ?y, ?i candidate ?r" --at 3 --json > years.json
ivory explain DATABASE years.json --match i I.6525 --match y 1167
```

In the combinations using `Columns.R.1750`, claim 1 uses the end date. In the others, claim 0 of `Reading.R.1750` uses the wording and the row identifier. Both proofs use the same link. Its declared premises identify the two extracted rows. The occurrence I.6512 shares the printed ID with I.6525 and has a separate link.

Use the variable name without `?` and the exact string from the finding's `values`. Text values include their quotation marks. All filters must match. A match can occur under several combinations or in several contexts. The original query stays intact, including any calculations and disputes. Outcome, combination, finding and claim numbers count from zero. Each combination shows its own reported sets of grounds and one witness per set. A qualification limits a result. An assumption can enter a derivation without a source trace.

An unfiltered explanation includes gaps, partial sums, refused sums and contradictions. If the choices admit no combination, the explanation says so. A refused question has its own explanation. With filters, only matching findings appear. A missing match, a filter on a refused question or a failed reproduction stops the command with exit code 2.

Follow the numbered claims to the interpretations, premises, traces, sources and recorded agents below the findings. Reported statements can cite other reported statements. Decisions, releases, original choices and the other conditions of a combination describe the view in which the result holds. Their presence implies no endorsement by the requester. The context dictionary covers the original report. A trace can include a whole source row, even in filtered output. Keep the report and explanation with the local research material. Use `reproduce` for older versions.

### Follow a derivation

Since version 2 the answer report pairs each `grounds[i]` with `witnesses[i]`. The latter records one derivation for that set of grounds. When several readings give the same finding, open the corresponding branch in `by_combination` to check a particular reading.

1. Follow each pair `[id, n]` in `claims` to `interpretations[id].claims[n]`. Positions start at zero. The claim text gives the statement, rule or constraint used. A rule lists the operations written in its conditions and conclusion. The question has its own list of operations.
2. Follow `interpretations[id].agent` to the author. A premise can explain why a reading is available without any of its own claims being evaluated for this result. Follow `premises` and `traces` separately.
3. Read `reported` as IDs of statements used as reported content. The witness of a derivation is a record of the computation. It gives no assurance that anyone witnessed the historical event.
4. If present, `qualified_by` identifies additional inputs that limit the scope of a value or the certainty of a denial. One statement can supply a value and also weaken a denial in another condition.
5. Since version 3, read `calculations` on the witness and separately under `qualified_by` where present. Each entry gives `at` as `question` or a claim position, the `operation`, its `operands` and the `result`. For a sum, `items[i]` identifies the entry supplying `operands[i]`. A comparison shows the bounds before it narrows them. A computed date can include a fraction such as `1700-01-01 + 0.5 [day]`.

In the [rye case](../cases/quantities-5-rye.ivory), ask how much can be converted. At the first revision the conversion uses a ratio of 4/5. The program writes it as `0.8`. The two purchases supply 40 and 48 Arnsee scheffel. The later reading divides 4/5 by 9/10, so the second purchase supplies 160/3 and the total becomes 280/3. Both membership and addition use this conversion. The witness lists each distinct calculation once.

Now ask for all purchases. There is no conversion for the third purchase. The amount appears in an `incomplete` gap and the total remains unknown. Version 4 adds `subtotals` to an outcome whenever a gap has a number. Follow `subtotals[i]` for `combinations[i]`. Match each entry to its gap by `sum` and `missing`. The `property`, outer `bindings` and `within` distinguish such cases as two pages with the same subtotal. The last calculation of each witness has operation `subtotal`. Its operands cover only the included entries. A missing entry can still appear in the evidence for membership. The program makes no claim that its price was zero.

In the workshop example below, the first answer uses claims 0 and 1 of `Calendar`, claim 0 of `DeathAfter1705` and claim 0 of `Workshop`. After the edit, `Death1702` supplies the death date. A rule that was merely considered can still appear in the search context. The witness does not enumerate every proof, intermediate value or evaluation step.

Version 5 records `contradiction_evidence` whenever an evaluated combination is excluded by a contradiction. Each entry gives the `combination`, its `grounds`, the `kind` of conflict and a `witness`. An empty combination means that no choice was needed. Follow the claim positions and any `qualified_by` entries as for a finding. The kinds are `denial`, `not_applicable`, `single_value` and `identity`. A single set in `contradictions` can occur in several entries. For example, two [alternative calculations](../tests/contradictions.rs) yield 6 by adding 3 to 3 or multiplying 3 by 2. A claim denying 6 excludes both combinations.

Version 6 adds `recorded_at` to each record in the evidence. In the [correction example](../tests/recording.rs), the question at revision 4 cites `Correction` at revision 3, position 2. Open the third commit and count records from zero. The first claim of that interpretation is `["Correction", 0]`. The claim index counts within the interpretation. The record position counts within the commit, including records omitted from the answer.

### Why a dispute matters to the question

Version 7 includes `search.relevance` when the first pass enlarges the initial set of interpretations or an exact contradiction excludes a combination. Start with `question`, the IDs reached by the probes in the first pass. Read `steps` in order. Each step adds the IDs in `added` to those already reached. Their union with the initial set must equal `relevant`.

- For `via: dispute`, all IDs in `side` were already in scope. Together they suffice to reach one side of a possible dispute in the first pass.
- For `via: choice`, at least one member was in scope. The other members and their premises enter the search.
- For `via: choice_member`, the dispute involves the indicated `member`. Its exclusion could settle a choice. The choice can matter even when all its members were already in scope.

The last two steps use `group` as a zero-based index into `groups`. Its `members` are the effective alternatives in this view. Follow `records` to the declarations in `alternatives` for their original members, authors and grounds. Several declarations can yield the same members after a correction.

In the [late reading test](../tests/disputes.rs), the search initially reaches `Base` and `Z`. Each asserts the statement in the question. Of these two, only `Z` also asserts the disputed fact, on the premise `Base`. The step cites both. An earlier reading `I00` on that same premise already contradicts `Denial`. The exact proof can therefore cite `Base`, `I00` and `Denial`. Withdrawing `Z` removes the connection to the question.

Check `contradiction_evidence` to determine which combinations actually failed. The search treats numbers as unknown. It can reach a denial of 2 when an interpretation states 1 and exact evaluation finds no contradiction.

### Inspect a rule application

Version 8 adds `applications` to a witness when a rule produced a conclusion or projecting an answer would hide a question variable. The same field under `qualified_by` gives the applications that restrict a result. Read `at` as a claim position or as `question`. The keys in `bindings` are local variable names without the question mark. The fields `within` and `holds` give scope and certainty. A rule also gives the `subject`, `property`, `value` and `denied` flag of its conclusion before further constraints. A subtotal can name the rule that attempted the sum without showing a successful application of that rule.

In the [path example](../tests/bindings.rs), the very same rule extends a path twice. It first binds `x` to b and `y` to c, then `x` to c and `y` to d. The later edge back to c adds nothing to the proof of d. For a register question returning only the locality, the question application also identifies the target row used for the lookup. Compare the entries under `by_combination` when two alternatives give the same answer.

### Compare revisions and reproduce older reports

In a revision comparison, `changes.witnesses` includes the evidence for subtotals and excluded combinations. A change of derivation can leave the sets in `contradictions` unchanged. A different reported statement can support the same amount under the same interpretation. Reproduction checks every original field. Version 1 predates witnesses. Version 2 uses its original choice of claim positions across rule rounds and omits calculations. Since version 3 the first witness for unchanged grounds survives. Versions 1 to 3 omit the separate subtotal evidence. Versions 1 to 4 omit the separate evidence for contradictions. For versions 1 to 5 the program removes recording locations from the fresh result before comparison. For versions 1 to 6 the program also omits the search path from the fresh result. For versions 1 to 7 it groups refusal causes without the new applications and omits those applications throughout. The saved report stays intact. A corrected answer or a different number of evaluation steps can still cause an older report to fail reproduction.

When a repeated request produces a different report, `reproduce` exits with status 2. Read one location per changed top-level section. For example, `/outcomes/0/findings/0/witnesses/0/claims/2/1` points to the claim position in the third reference of the first witness. Indices start at zero. A slash inside a key appears as `~1` and a tilde as `~0`. A path locates a difference. Further differences in that section may remain.

The [earlier gift report](journal.md#2026-12-30-locating-differences-in-saved-reports) gives `/effort/steps (saved 132, recomputed 125)`. This difference alone fails strict comparison. A changed interpretation can also appear under `/interpretations` even if the answer text stays the same. A missing key differs from an explicit null. Extra keys outside the known format are reported at their containing object. The message omits their names and all source text. An unavailable revision or requester prevents replay before the comparison begins.

## Keep questions open

Load [basic-persons.ivory](../cases/basic-persons.ivory) into a new database with `ivory load cases/basic-persons.ivory people.db`. Start `ivory session people.db`. Each input line is a JSON object. The following example changes the database.

```jsonl
{"op":"watch","name":"closure","question":"find ?when where workshop closed ?when"}
{"op":"report","name":"closure"}
{"op":"append","at":2,"script":"on 2026-12-30\nwithdraw DeathAfter1705 by ScholarA because \"Reconsider the letter\"\ncommit \"review\""}
{"op":"report","name":"closure"}
{"op":"forget","name":"closure"}
```

Withdrawing a reading about a death changes the inferred date of the workshop closure. The initial interval spans 1705 to 1724. The remaining reading gives 1702 to 1704. Save the first `report` object to reproduce it later.

Each reply gives `ok` and the current `revision`. A malformed request or stale edit returns `ok: false` and an error. A valid question can have a refusal in its report and become answerable later. Each name is unique while registered. Optional fields on `watch` are `as` for the perspective, `by` for a declared requester and `without` for an array of excluded IDs. The caller has direct write access. Names supplied by the caller are unauthenticated.

The reply to a successful `append` gives sorted lists of question names.

- `rechecked` names changed refusals detected by validation alone.
- `reselected` names repeated searches. A limit reached in the first pass can change a refusal before exact evaluation.
- `recomputed` names questions that entered exact evaluation.
- `changed` names differences in findings, displayed grounds and witnesses per combination, relevant readings, gaps, contradictions or refusal. A change to attribution, enumeration order or effort alone does not count.
- `uncertain_grounds` names recomputed pairs of answers where either side has a shortened list of grounds. Further changes can be hidden even if the name is absent from `changed`.

The current report includes updated decisions and evidence even when the answer was reused. End of input releases the file lock and discards the in-memory registrations. Confirmed edits remain in the database.

### Resume questions after closing the database

1. In the example above, send `{"op":"checkpoint"}` immediately after registering `closure`. Save the `checkpoint` object from the successful reply. It contains the registered questions, their perspectives, exclusions and requesters, the revision and checksums. The caller chooses where to store it. Treat the question texts and names as research data.
2. After the withdrawal, open a new session on the same history. Send an object with `op` set to `resume` and `checkpoint` set to the saved object. Use a session with no registered questions. A damaged checkpoint, an unsupported version or a different history through the saved revision fails the request.
3. Read `events` in revision order. Each element gives the revision and the same lists as a live update. The withdrawal at revision 3 changes `closure`. At the original revision the list of events would be empty. Restoring questions never submits an edit.
4. Send `{"op":"report","name":"closure","at":2}` for the earlier answer and omit `at` for the current one. The outer `revision` gives the database head. The nested `report.revision` identifies the requested state. If the named requester did not yet exist at that revision, the request fails.

The checkpoint is a snapshot of the questions at the time of saving. Save a new one after adding or forgetting questions. Earlier copies remain usable with their own question sets. Reopening recalculates the baseline and intervening results with the current evaluator. Keep the original reports for [reproduction](#inspect-and-revise-a-result). Checksums detect accidental changes and cannot establish authorship.

## Entries

```
on 2026-12-27                                  # date of the interpretations that follow
agent A person "Editor A"                      # or: machine
context lb "pound of haller"                   # units, styles of dating, periods, standpoints in law
context legal_1641 "Law as seen from 1641" in law

source S1 synthetic "Sale charter, 1412"       # or: historical
  S1.a "line 1" wording "Ich Cunrat ..."       # a trace: id, place, wording or feature, content
  S1.b "seal" feature "Detached and reattached"
trace S0.c of S0 "f. 2r" wording "Item"        # a further trace of a source recorded earlier

claim R1 by A from S1.a, S1.b given R0 because "Same hand"
  sale seller Cunrat                           # all claims of one entry stand and fall together
  sale price 40 [lb]
claim W1 by A assumed because "General rule"   # neither traces nor premises
  ?x grandfather ?z if ?x father ?y, ?y father ?z
claim R2 by A from S1.a replaces R1 because "Read again"
  sale seller Konrad

choice C1 by A one of R3, R4 because "..."          # exactly one holds
choice C2 by A at most one of R5, R6 because "..."  # possibly none
release C1 by A because "..."
withdraw R4 by B because "..."                 # only by its author, or a person for a machine
adopt R3 by B because "..."                    # counts in the view of B, see `as`
adopt C3 by B because "..."                    # a choice of a machine binds B from now on
reject R3 by B because "..."

reported Q1 Haan burned barn                   # a statement that nobody vouches for
commit "before"                                # stores everything above as one revision
```

Every id is used once in a script, across all kinds of record. Ids and names begin with a letter and contain letters, digits, `_`, `-`, `.`, `/` and `'`. A word that has a meaning of its own at a place, such as `if` after a value or `single` at the beginning of a claim, cannot be used there as a name. Things of the past need no entry of their own.

In quoted text a backslash gives the next character another meaning. `\"` is a quotation mark, `\\` a backslash, `\n` a new line, `\t` a tab, `\r` a carriage return and `\u{E9}` the character with this number.

## Claims

| Form | Meaning |
|---|---|
| `subject property value` | The property has this value. |
| `not subject property value` | It does not have this value. |
| `... within law` | Limited to a context. It also applies in contexts that belong to it. |
| `statement if condition, condition` | A rule. If all conditions hold, so does the statement. |
| `single date` | The property has one value for each subject. Ranges stated for it narrow each other, and values that cannot be reconciled contradict each other. Two names do so only if someone says that they belong to two things. Any other value than the recorded one is denied. |
| `distinct a, b, c` | No two of these names belong to one thing. |
| `a is b` | Both names belong to one thing. What is stated of one is found for the other. This cannot be limited to a context. |
| `not a is b` | They belong to two things. |
| `complete ?x member dyers` | Everything that fits this pattern is recorded. What is not recorded is denied, and the denial rests on this claim. Without such a claim silence says nothing. The record is read by name, so whoever thinks that a listed name means the one asked for has to record that as a possibility. Nothing is denied while something recorded cannot be compared with it, such as a date of unknown style. |
| `disjoint y1431, y1440` | No two of these contexts overlap. Otherwise two contexts can always overlap, as a place and a period do, and statements limited to one of each are used together. |

## Values

| Form | Meaning |
|---|---|
| `Cunrat` | A thing |
| `"dono dedit"` | Text |
| `40`, `1/2`, `0.5` | A number |
| `40 [lb]` | An amount in a unit. The unit is a context. |
| `13..15`, `3150..`, `..60`, `..` | One number somewhere in the range. Two dots alone stand for any number. |
| `3 \| 5..7` | One number among these |
| `1412-10-16 @modern`, `1412-10 @modern`, `1412 @modern` | A date, as exact as the source gives it. The style is a context. |
| `1346..1346-02-20 @court` | One day somewhere between the beginning of the first and the end of the second date. A month in which the year begins lies in two parts. |
| `absent destroyed` | There is no value. Reasons are `destroyed`, `not_recorded`, `illegible`, `not_applicable` and `not_found`. Two missing values are not one value, and a missing value is not counted. Only a variable that a question asks for shows the reason. `not_applicable` contradicts any value. |

A style of dating is resolved through two claims about it, `modern calendar "julian"` (or `"gregorian"`) and `modern year_begins "01-01"`. A year is named after the 1 January that falls into it, or that precedes it if the year begins between January and August. Without both claims a date cannot be compared.

## Conditions

Conditions are evaluated from left to right, so a variable needs a value before it is compared or calculated with.

| Form | Meaning |
|---|---|
| `?x father ?y` | Finds everything stated or derived. Variables take any value. |
| `?x date 1412-10 @modern` | A range asks for any value in it. The answer is certain if everything the record allows lies in the range. |
| `not ?x father ?y` | Finds stated or derived denials. If the names are known, it also finds what is missing in a record claimed to be `complete`. |
| `?x price ?n [lb]` | Finds amounts in this unit and takes the bare number |
| `?x owner ?y within law` | Finds what applies in this context. Without `within`, everything is found, and the answer names the contexts to which it is limited. |
| `?a < ?b`, `<=`, `=`, `!=`, `>=`, `>` | Comparison. If it holds only for some of the possible numbers, the result is marked as possible. Later conditions use the narrowed closed bounds where available. |
| `?n := ?a * ?b` | Names a calculated value |
| `?n := count ?x of (...)` | Number of different things found. It is a range if some names may belong to one thing. It is zero only if everything in question is denied or fails a comparison, or if the record is claimed to be `complete`. |
| `?n := sum ?x price of (...)` | Add one price per distinct item. A gap names missing prices or incompatible units. Only a [safe subtotal](core-model.md#when-a-sum-is-justified) is shown. `sum ?x price within law of (...)` takes the values that apply in a context. |

A variable can be given a value only once. Calculations use `+`, `-`, `*`, `/`, brackets and the following functions. The units `day` and `year` can be added to dates, for instance `?d + 2 [day]`. The difference of two dates is counted in `[day]`. A unit after a product counts the whole product. After a sum or difference it belongs to the last number, so `(?a - ?b) [lb]` needs its brackets. To convert units, multiply the bare numbers and give the new unit: `?x worth ?n * ?r [d] if ?x price ?n [lb], lb pence ?r`.

| Function | Meaning |
|---|---|
| `from(?a)` | Not earlier or smaller than `?a` |
| `until(?a)` | Not later or greater than `?a` |
| `span(?a, ?b)` | The interval from the lower bound of `?a` through the upper bound of `?b`. Thus `span(?n, ?n)` fills any gaps in the range of `?n`. |
| `or(?a, ?b)` | One or the other |

When both operands of a comparison or arithmetic operation are the same variable, they refer to one choice within its range. For a resolved date, `?d <= ?d` holds and `?d - ?d` gives `0 [day]` even when only the year is known. For a number that can be 2 or 5, `?n + ?n` gives 4 or 10 and `?n * ?n` gives 4 or 25. Division by itself gives 1 only when zero is excluded. Unit and calendar requirements still apply. The same test applies to identical arithmetic expressions built from variables, units and exact constants. Two variables with identical ranges can describe different occurrences. Their bounds alone establish no such dependency.

A reported statement can be asked about through the properties `reports_subject`, `reports_property`, `reports_value` and `reports_denial` (`"yes"` or `"no"`) of its id. `Barbara said Q1` is then an ordinary claim about what was said.

## Questions

```
ask "1. Who bought the mill?" at "before" as A
  find ?who where sale buyer ?who
  -> R3: ?who = hospital because R1 R3
  -> R4: ?who = Ulrich
  -> contradiction: R2 R5
  -> gap: S3 and S4 might be one thing
```

`at` names the commit after which the question is asked. `as` asks in the view of an agent. This view contains what the agent adopted and nothing else. Own claims have to be adopted as well, because an author can put forward readings without deciding for one. `without R3, R4` asks what would follow if these interpretations had been withdrawn. Both can be left out. `whether` instead of `find ... where` asks if the conditions are met, and is answered with `yes`, `possibly`, `no` or `denied`.

Each expected line gives one outcome. Before the colon stand the picks under which it follows, joined with `+`, or `always` if no open choice matters. Several combinations with one outcome are joined with `or`. Picks that follow from others can be left out, as long as the line names all combinations of the outcome and no others. `neither R5 R6` means that no member of an open choice holds. After the colon stands what was found, with several findings separated by semicolons.

| Finding | Meaning |
|---|---|
| `?who = hospital` | Certain under these picks |
| `possibly ?who = hospital` | Depends on numbers or dates that are not known exactly |
| `not ?who = hospital` | Denied |
| `no`, `no ?a = ...` | Everything recorded that comes into question certainly fails one of the conditions. If something remains of which nothing is known, the answer is `nothing`. |
| `nothing` | The database has no answer. This says nothing about the past. |
| `... within law` | Limited to these contexts |

Numbers are shown as decimals where that is exact. Each finding names the interpretations it rests on, with alternatives joined by `or`. A count or sum names one way to everything that was counted, and which one can depend on the ids if several are equally short. A count retains each independently sufficient scope. Suppose that a appears under both law and custom, while b appears only under law. When a and b are distinct and the contexts exclude each other, the count is two under law. If b also appears under custom, the count is two in each context. A narrower repetition cannot limit a general zero. If ranges narrow each other, the finding can name more of them than would be enough.

All outcomes must be listed. Lines with `contradiction:` and `gap:` and the reasons after `because` are compared where they are given. Reasons have to be one of the alternatives, complete and without additions. A question about a name that no record mentions is refused with `refused: no record mentions ...`.
