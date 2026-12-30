---
title: Testing
project:
  name: Ivory KLEIO
  repository: https://github.com/DigitalHumanitiesCraft/ivory-kleio
method:
  name: Promptotyping
  url: https://lisa.gerda-henkel-stiftung.de/digitale_geschichte_pollin
template:
  name: Testing template
  version: "0.3"
  url: https://dhcraft.org/Promptotyping/templates/testing.md
status: draft
language: en
created: 2026-09-05
updated: 2026-12-30
related: [specification, engine-architecture, agent-interface-specification, temporal-specification, architecture, research-methodology, journal]
---

# Testing

This document owns verification procedures and their evidence limits. [Core model](core-model.md) defines the behavior of the prototype, [Temporal specification](temporal-specification.md) that of the earlier experiment. [Specification](specification.md) owns the research requirements. [Journal](journal.md) records observed runs and review findings. A passing test establishes conformity within its declared scope. Historical adequacy needs identified source evidence and scholarly review.

## Deterministic strategy

The semantic core receives all relevant inputs explicitly. Equal validated ordered input, query, domain and rule version must produce equal structured output. A deterministic output can preserve several possible historical interpretations. [The contract](temporal-specification.md#determinism-and-equivalence) defines which comparisons require full result equality and which preserve only the possibility answer.

Tests use fixed inputs, complete enumeration within a stated size, or random collections from a fixed seed. Expected answers are stated independently or computed through a different representation. They never come from the operation under test, with two exceptions named below, namely the comparison of the selection with the whole collection and the stories file. No test depends on a live model, network response, current time or random historical interpretation. Random temporary directory names isolate file operations and never enter the compared research result.

## Reference model acceptance

The [temporal case](../research-artefacts/cases/temporal-alternatives.md) states the synthetic assumptions and expected answers before implementation. The [JSON input](../research-artefacts/cases/temporal-alternatives.json) encodes those records. The exact data and operation versions belong to the temporal specification.

Use rustup and the compiler declared in [rust-toolchain.toml](../rust-toolchain.toml), currently Rust 1.98.1 with rustfmt and Clippy. Cargo.lock fixes dependency resolution. No C compiler is needed. From the repository root, fetch dependencies once, then run the checks offline:

```sh
cargo fetch --locked
cargo fmt --all -- --check
cargo clippy --locked --offline --all-targets -- -D warnings
cargo test --locked --offline --all-targets
cargo test --locked --offline --doc
```

`cargo test` includes the actual `ivory-temporal` process tests and can be repeated without changing output paths. The tests receive Cargo's built binary directly and use fresh temporary directories. They invoke no nested Cargo process. Run the human-inspectable example separately:

```sh
cargo run --locked --offline --bin ivory-temporal -- research-artefacts/cases/temporal-alternatives.json 1705 target/temporal-roundtrip.json
```

The three arguments are an input snapshot, an integer query year and a new output path. The program saves, reopens and compares complete records and results. Its JSON report gives `false` for record A and `true` for B at 1705, with `round_trip_verified: true`. For another manual run choose a new output filename. Existing destinations are refused. Invalid input produces a nonzero exit status and an error on standard error. File writes have no transaction or recovery guarantee.

## Prototype acceptance

[Core model](core-model.md) states the behaviour, and the [case catalogue](../research-artefacts/cases/catalogue/README.md) the questions a database for historical information should answer. The same Cargo commands run all tests.

| Layer | Independent basis and assertion | Executable source |
|---|---|---|
| Cases | The files specify expected answers, written before the first run for the catalogue. The [checker](../src/script.rs) compares all outcomes or the exact refusal. It checks for the presence of gaps, contradictions and sets of grounds only where the file names them. | [cases.rs](../tests/cases.rs), [cases/](../cases/) |
| Rules of the kernel | The smallest example for each rule, with its expected answer | [rules.rs](../tests/rules.rs) |
| Evaluation | A second, deliberately simple evaluation of everything at once for many random collections. It has to find the same conclusions, the same contradictory combinations and the same answers. Explanations that rest on no count, denial or complete record are checked to be sufficient, and those about things, chains and identity also to be minimal. | [evaluation.rs](../tests/evaluation.rs), [simple evaluation](../tests/simple/mod.rs) |
| Numbers and dates | Day numbers and dates against a count day by day, years of several styles, all small sets of numbers against their elements | [values.rs](../tests/values.rs) |
| File | A [simulated disk](../tests/disk/mod.rs) stops or fails at every write and synchronisation, twice in a row. After a power cut it keeps every subset of the sectors that were not synchronised. Every byte of a sample is changed, the sample is cut off at every length, and lengths and numbers are falsified with a correct checksum. | [log.rs](../tests/log.rs) |
| Records | After every commit and every refused one, the state equals the one built anew from all commits. All case files and random records of every kind come back unchanged from the file and from the notation. Random changes to the content with a correct checksum are refused or read as what they say. A second program is kept out while the file is open. | [store.rs](../tests/store.rs), [random records](../tests/random/mod.rs) |
| Indexes | A plain pass over all records. Every search is compared with it after every commit and every refused one, for all case files and random collections. | [tests.rs](../src/index/tests.rs) |
| Selection | The evaluation of the whole collection. Answers, grounds, contradictions, gaps and relevant interpretations have to be equal, unless the whole collection exceeds the limits, for all case files and for [random collections](../tests/mixed/mod.rs) with nearly everything the notation can say. The same questions to a small and a large register have to cost the same. | [selection.rs](../tests/selection.rs) |
| Repeated operands | Contrast one uncertain reading used twice with two independent entries having equal bounds. Check all six comparisons, arithmetic, units, gaps, unbounded intervals, overflow, the interval constructor and rule withdrawal. A second calendar, stated or deduced, must prevent a date from settling a conflict or surviving beside independent evidence. Mix alternatives and aliases into random collections. Compare selected and whole answers, including the shared zero under both subtraction alternatives. | [calculations.rs](../tests/calculations.rs), [selection.rs](../tests/selection.rs) |
| Disputes | Below, at and above the display limit, derive the expected relevance from the premises. Contrast sharing one premise with a complete hidden path. Check products, successive disputes, open alternatives, reordered readings, reuse and withdrawal. Require the full side of each dispute and the exact additions at successive steps. Check that the first pass can include a denial that exact arithmetic dismisses. Resolve repeated choices after replacement and release. Require one group for many declarations and disputes. Combine aliases and choices with mixed records. | [disputes.rs](../tests/disputes.rs), [selection.rs](../tests/selection.rs) |
| Stagville | Check the [proposed readings](../research-artefacts/cases/stagville-currency.md) under separate changes to the rate and repeated unit. Check each purchase link, both valuations of the tobacco, the gaps and grounds, the written and calculated price in S1 and retrieval of the earlier reports. Check the arithmetic independently in shillings. | [stagville.rs](../tests/stagville.rs), [calculation](../research-artefacts/cases/check_stagville_currency.py) |
| Reference checks | Specify the entry pairs and claim positions independently of the sum. Compare raw and converted operands, remove links, vary contexts, rename variables and reorder proofs across the display limit. Replace a proof while retaining the refusal. Check selection, full evaluation, session updates and replay. | [reference_sums.rs](../tests/reference_sums.rs) |
| Process | The built `ivory` program | [program.rs](../tests/program.rs) |
| Explaining a saved finding | For each branch of a merged outcome require its own claims and exclude the other branch's claims. Change a trace outside the filter and require refusal before output. Check nested quotations, repeated decisions, corrections, qualifications, incompatible choices, contradictions, subtotals and shortened lists. | [Process tests](../tests/explain.rs), [saved finding](notation.md#explain-a-saved-finding) |
| Individual changes | Compare preview, withdrawal and reverse comparison. Keep gains and losses separate from changed grounds. Test a conflict, an empty adopted view, refusals and a joint premise named `or`. Compare independent ways above the display limit with the same ways in separate branches of a merged outcome. | [Process tests](../tests/program.rs), [interpretation of the counts](notation.md#inspect-individual-changes) |
| Reproduction diagnostics | Change effort alone, then change source text, interpretation, witness and report shape together. Require a location per changed section. Check extra and missing array members, missing nulls, a refusal replacing an answer, an escaped agent ID and an unknown requester. The saved input must remain intact. | [Process tests](../tests/program.rs), [contract](specification.md#differences-during-reproduction) |
| Evidence | Resolve grounds, alternatives, exclusions, agents and source addresses. Check agreement under mutually exclusive readings, incomplete evidence, expressions and nested reports. | [evidence.rs](../tests/evidence.rs) |
| Recording order | Move a decision across a commit boundary without changing the final answer. Require strict reproduction to fail. Check repeated decisions and releases after filtering unrelated events, a refused edit, earlier annotations entered later, a requester on a refused question, export and session recovery. | [Recording tests](../tests/recording.rs), [version 1](../tests/fixtures/alternatives-v1.json), [version 5](../tests/fixtures/contradiction-v5.json) |
| Derivation witnesses | Require the stated claim positions for a multi-step derivation, a sum, a zero count, alternative readings, a recursive rule and a change of rule with the same grounds. Check limiting evidence independently of condition order. Resolve every position and report ID in the catalogue. Reject altered reports in each format. | [witnesses.rs](../tests/witnesses.rs), [catalogue](../tests/evidence.rs) |
| Rule applications | Derive the two steps of a cyclic path by hand. Exchange the omitted name and check the hidden variables with unchanged findings and grounds. Test a calculated filter with a direct constraint, one or two derivation steps and withdrawal. Reject a change of subject during reduction. Accept a change to an unused binding. Reproduce earlier reports with grouped refusal causes. | [bindings.rs](../tests/bindings.rs), [refusal](../tests/fixtures/refusal-v7.json), [contradiction](../tests/fixtures/contradiction-v7.json) |
| Calculations | Derive the two rye totals from the recorded rates. Check intermediate operands, units, comparisons before narrowing, fractional dates, denials, zero counts and separate paths to the same value. Compare selected and whole answers. Reproduce the fixed reports issued by `6c88542` and reject changes to the old claim positions or a new branch calculation. | [calculations.rs](../tests/calculations.rs), [conversion](../tests/fixtures/calculation-v2.json), [cycle](../tests/fixtures/cycle-v2.json) |
| Subtotals | Check equal gaps on two pages and under competing rates, a zero operand, a missing entry, a change of reported evidence, rule attribution and conflicts of context in both orders. Require a witness for every numerical gap and exclude the missing IDs from its operands. Replay an earlier report and reject changes to the recorded value. | [subtotals.rs](../tests/subtotals.rs), [fixed report](../tests/fixtures/subtotal-v3.json), [catalogue](../tests/evidence.rs) |
| Contradictions | Require a witness per excluded combination. Compare two calculations ending in the same denial, a change of reported input, distinct scopes that meet only through a third claim and a smaller conflict that uses different claims. Check distinct names under an unidentified third name, a rule blocked by disjoint contexts and a count with no common scope. Compare both search modes and reject changes to the earlier format. | [contradictions.rs](../tests/contradictions.rs), [fixed report](../tests/fixtures/contradiction-v4.json), [catalogue](../tests/evidence.rs) |
| Counts and revisions | Compare a contextual zero with an independent complete list. Identify two names, withdraw the identification and require the gap to return. Add the only compatible proof after 1, 31, 32, 33 and 64 incompatible readings, then withdraw it. Check the original and restored session reports, the changed questions and the positions of the claims. A trial removal must not settle a disputed calendar, a year boundary or a range so that a previously blocked rule explains the conflict. | [Scope and conflict tests](../tests/contradictions.rs), [disputes](../tests/disputes.rs) |
| Revision | Refuse stale and malformed changes. Distinguish changed answers, changed grounds, different choice records and an inconclusive comparison. | [revision.rs](../tests/revision.rs) |
| Session | Register the case questions before the first record and reproduce each report after each commit. Compare random edits and refusals with fresh queries in a separate store. Check exact calls independently, including a refusal before the exact pass. Exercise the live protocol and reopen the database. | [session.rs](../tests/session.rs), [session changes](../tests/session_changes.rs), [call counters](../src/session.rs), [session program](../tests/session_program.rs) |
| Saved questions | Restart the process and compare every intervening event with live updates. Withdraw support and restore it under one perspective. Test previous answers, exclusions, requester, refusals, forgotten questions, changed definitions and a different history at the same revision. Repeat the catalogue with a checkpoint at revision zero. Check both reading and writing against the fixed sale example. | [checkpoint.rs](../tests/checkpoint.rs), [fixed checkpoint](../tests/fixtures/checkpoint-v1.json), [session.rs](../tests/session.rs) |

The random collections come from a fixed seed. For the evaluation and the selection the variable `IVORY_SEED` gives another one, to search further. The tests also stop if an answer rests on an interpretation that the selection had not accepted, because this shows an oversight even where the answers are equal. If selection and whole collection give different answers, the test leaves out every line that is not needed for the difference and shows the rest.

The collections of the comparison with the simple evaluation contain rules, denials, identities, premises, alternatives, contexts, single values, whole numbers with units, years, thresholds, counts, complete records, withdrawals and replacements. The simple evaluation does not know fractions, months and days, sums, other calculations, a context named in a rule, reported statements and the views of persons. These rest on the rules and cases alone. The collections for the selection contain them as well, but there the evaluation is only compared with itself, so an error that both runs share remains unnoticed.

Four deviations are known and left out of the comparison.

- The context to which a count is limited can be one of several.
- A count or a sum names one way to everything counted, so its grounds are not checked.
- A "no" rests on everything that failed, so its grounds are not compared.
- Two rules about one unknown number are treated as independent by both evaluations, as the [core model](core-model.md#limits) states.

A case can be checked and questioned by hand. `load` refuses a file that exists, so a second run needs another name.

```sh
cargo run --locked --bin ivory -- check cases/quantities-3-fire.ivory
cargo run --locked --bin ivory -- load cases/basic-persons.ivory target/persons.ivory-db
cargo run --locked --bin ivory -- ask target/persons.ivory-db "find ?when where johann_meier died ?when"
cargo run --locked --bin ivory -- ask target/persons.ivory-db "find ?when where johann_meier died ?when" --at 1
cargo run --locked --bin ivory -- why target/persons.ivory-db Death1702
cargo run --locked --bin ivory -- claims target/persons.ivory-db --about johann_meier
cargo run --locked --bin ivory -- uses target/persons.ivory-db Death1702
cargo run --locked --bin ivory -- verify target/persons.ivory-db
cargo run --locked --bin ivory -- export target/persons.ivory-db
```

The [stories file](../cases/stories.ivory) asks the questions behind the [user stories](specification.md#epics-and-user-stories). It was written after the program had been tried on the same records. It shows how far a story is met and is no independent test.

An expected answer in a case file may be corrected only if the case description was wrong, and with a comment that says so. If the kernel cannot give an expected answer, the file says `Not covered` with the reason.

The program can also end while the power stays on, and creating the file can be interrupted. After a write of many sectors failed, only its first and last changed sectors are tried in every combination. Nothing tests that the directory is synchronised.

The simulated disk assumes that sectors of 512 bytes are written completely or not at all and that a successful synchronisation keeps its promise. After a failed one, programs still see the new content although it is not durable. A power failure on real hardware has not been tested.

These checks give the same result on every run. The checks of crashes, changed bytes and cut files are exhaustive within the stated size, and the random collections are a sample. None of them shows that the program is free of errors. A mathematical proof is conceivable for small parts such as the form of a record and the recovery, and is not planned. Whether a reading is right remains a decision of historians.

### Complete delivery

Run the [delivery check](../scripts/check_regesta.py) with Python 3.11 or later and the two local CSV files identified in the [journal](journal.md#2026-12-30-regesta-and-register). Supply a new report path if keeping the measurements. The source files and generated database stay outside version control.

```sh
cargo build --locked --offline --bin ivory
python scripts/check_csv_reader.py --ivory target/debug/ivory
python scripts/check_regesta.py --ivory target/debug/ivory --sources "$RI_DIRECTORY"
```

The [synthetic check](../scripts/check_csv_reader.py) covers identical copies, repeated records, blank keys, embedded script syntax and failed replacement of existing output. The delivery check pins both file hashes. It builds expected trace addresses and links directly from the CSVs, independently of the converter and evaluator. Both reads use Python's CSV library. A dialect error shared by both reads may escape detection.

1. Compare every field, source address and occurrence in commit order. Equal rows must retain separate positions. Keep regesta without an incoming reference.
2. Compare every pair and its grounds with the independently enumerated exact matches. Compare the selected and whole-collection text answers, including the displayed grounds.
3. Use a hypothetical rule to read the citation of each possible target of one ambiguous row. Preview exclusion of the second target and of both targets across the delivery. Withdraw the first target's links in a new revision. For that row expect the same citation with fewer grounds. Check the surviving pairs across the collection.
4. Withdraw every remaining link. Expect no target-derived citation, an intact register reading and byte-identical trace output. Reevaluate the original revision, verify the file, reload the export and compare the new export. Reproduce the saved report against the restored revision.

On a separate copy of the complete first revision, read `start_date` and `end_date` as two labels for every regest. Assume the Julian calendar and a January year boundary solely for this experiment. Compare the signed difference with an independent subtraction of dates. The two calendars used for the calculation and its check have the same leap years over the tested interval. For ordered bounds also read the pair as a range for one unknown day. Require the difference of this day with itself to be zero, regardless of the interval width. For reversed bounds retain both labels, report the affected rows and their incoming candidate pairs and construct no range. Check the recorded assumptions, source, derived reading and operations after reopening. This tests the structured fields. The date wording and historical calendar still require interpretation.

On a copy of the first revision, register a locality and a date question for every register row. Withdraw the links to the first of the two ambiguous targets. Require the sets of repeated searches, exact evaluations and changes to equal the questions for the affected rows. For every question, check both reports against the values and grounds derived directly from the CSVs. Require exactly the expected sources, agents, traces, interpretations and withdrawals, including withdrawn links. Derive their original positions from the delivery order, the alternating trace and reading for each row, the order of the matched pairs and the subsequent withdrawal script. Compare SHA-256 digests of the full reports with sorted keys after removing the revision number. Require the observed differences to match exactly the expected questions.

Expect each field value to be certain and affirmed under the machine reading. This tests the extraction of the CSV contents. The evidence leaves the historical accuracy of the values open. Save the questions before the withdrawal. Start a second process after the edit, restore that checkpoint and require the same revision event. Compare SHA-256 digests of the ordered streams of all current replies, including revision numbers, evidence and effort.

For each witness of a locality, date or derived citation, compute the position of the target field from header order and the nonblank cells of the CSV row. The first claim states source membership. Expect the link statement and the selected field statement. Only the derived citation also uses the comparison rule. Both readings are premises of the link. The other fields of either row must stay out of the witness. Derive the hidden target ID and quoted value independently from the CSV. Check the question bindings for locality and date, the rule bindings for citation and the ground denial with no variables for a challenged link.

On a separate copy of the complete initial database, challenge each ambiguous match in turn. Use a hypothetical denial conditional on the target's UID. Withdraw the challenge before testing the other target. Each affected combination must give way to a contradiction. Expect the challenge, the link and the UID statement at its exact CSV position. Both row readings are prerequisites. Ask both which candidates the register has and which target the trial challenges. The first question reaches the link and its denial immediately. The second must first reach the hypothetical claim and the target reading, then add the link and register reading in a single step. Expect the same exact contradiction for both. Withdrawing the challenge must restore both candidates with their original grounds, certainty and polarity. An unambiguous control must keep its answer throughout. This experiment distinguishes contradicting a link from withdrawing it.

Ask the reverse question for every regest, including those without a register reference. Which register IDs cite it under the candidate links? Group the source rows by the ID printed in the register. Each occurrence gives separate grounds. For each pair of identical rows with two possible targets, assign the earlier row to the earlier target and the later row to the later target. In a separate copy reverse these assignments. In both trials withdraw only the competing links. The projected IDs must remain unchanged across the delivery. Each affected ID now has one witness per target, with complementary row addresses in the two trials. Check the original claims, bindings, withdrawals and revision positions. Only questions about the two affected targets should be recomputed. Repeat the checks of the revision event and the ordered replies after restart. Row order defines the experiment and supplies no historical evidence for either assignment. A regest without a match gives an empty result under this reading. It does not establish historical absence.

The [separate enumeration](journal.md#2026-12-30-register-ids-and-their-supporting-occurrences) tests the assumption behind these two assignments. In a session on the complete first revision, enumerate the binary vectors indexed by register row for the ambiguous citation. A bit selects the earlier or later target. Put the link to the other target for each row in the same `without` list for both questions. Register `find ?x where ?i candidate R.1830, ?i field_id ?x` and its counterpart for `R.1831`, read the reports and forget the questions before the next vector. For each target group the selected rows by their original ID. Compare each group with the bound rows and the corresponding link and reading claims. Both lists remain complete exactly when the two bits in every pair differ. This enumerates single-target assignments only. A row might also lack a target or refer to both.

For each withdrawal in the citation experiment, open a [session](notation.md#keep-questions-open). Register the target and original wording questions for every ambiguous register row and one unambiguous control, plus the derived citation. Derive the expected set of changed questions from the withdrawn pairs. Require exact evaluation of just those questions, complete displayed grounds and no changed validation refusals. Compare all remaining target values with the CSV matches, independent reports field by field apart from revision, and the derived report with a fresh process.

Any mismatch fails the run. Timings include file opening, index construction and output. Each session timing covers registration, both sets of reports and the write. A citation match is a candidate. The check cannot settle identity, the historical independence of two mentions or editorial accuracy.

### Register searches by year

The [year study](../research-artefacts/cases/regesta-years.ivory) compares search keys for the three regesta whose structured endpoints decrease. Each regest has two indexing policies. One uses the distinct years of its endpoint columns. The other follows the editorial date string for R.1668 and R.1750 and the wider dating reported in the archival history of R.2604. Both are projections for retrieval. Neither assigns an event to a definite day. The alternatives are exhaustive only for this experiment.

Derive all pairs from the complete CSVs and check which regesta have reversed endpoints. For each of the eight combinations, require exactly the triples of register occurrence, candidate regest and search year implied by these policies. Check the reading, field claim, bound wording, candidate link and both source occurrences. For the textual readings, compare each passage with the decoded field at its recorded range of Unicode code points. The end position is exclusive. The rules encode an interpretation of these passages. They cannot infer it from arbitrary prose.

On a copy withdraw the endpoint policy for R.1750. Require four combinations, no remaining 1177 hits in this subset, unchanged raw wording and continued access to the first answers after reopening. Every surviving 1167 hit for R.1750 must use its textual reading. A 1167 hit for R.1668 depends on a separate choice. Two register occurrences can have the same printed ID and year and still differ in their targets and grounds.

Pass `--keep-year-study DATABASE` to the [delivery check](../scripts/check_regesta.py) to keep the [three revisions](notation.md#inspect-year-searches) after all checks pass. Use a new local filename in a directory that supports hard links. The database includes the complete source texts and remains outside version control. The optional JSON report and the database require distinct paths. Without this option the database is temporary.

For the [individual comparison](notation.md#inspect-year-searches), derive a map from each triple to its sets of interpretation IDs directly from the CSVs and the two policies. Each set includes both row readings, the candidate link and the indexing rule. Compare every listed difference and both totals with this map. Check the preview against the committed trial in both directions. Set all three column policies aside together as a control. The union of triples can stay the same while other occurrences lose one of their grounds.

For the [explanation](notation.md#explain-a-saved-finding), check the open question, the preview and the committed trial. Enumerate the expected triples separately for each combination. Check each displayed set of grounds, claim position, rule application and binding against the CSV fields and indexing policies. Resolve each source occurrence by its record number and each passage by its offsets. Repeat with I.6525 and 1167 selected. The trial alone must show a withdrawal decision. The preview names the reading set aside in the view.

### Register searches by role

On a separate copy of the [year study](#register-searches-by-year), append the [role case](../research-artefacts/cases/regesta-roles.ivory). Keep both indexing choices open. Independently split each register role field on whitespace and compare the resulting vocabulary with the explicit rules. Use the complete field for the stricter alternative. Check both indexes separately with the recorded entry types, including entries without a matching role on the other side.

For each regest and each combination of choices form all ordered pairs of matching register occurrences. Check the [joint search](notation.md#inspect-register-roles), repeated variable, unequal names and unequal ID strings separately. Include combinations with no hits. Compare each binding, strength, set of grounds, cited statement, rule application and source row. An unequal pair of unconstrained names has the strength `possible`. Different literal ID strings compare as `certain`. Count regesta separately from pairs.

Withdraw only the candidate link for I.2330 and R.210 in the trial. Recompute the expected answers from the remaining links. Check the reported changes and the raw role field in both revisions. The two inequality searches must keep their findings and lose the relevant readings of that link and its two rows. Reopen the trial and reproduce the original joint report. The optional saved year study stays at revision 3.

At each revision compare the complete joint report with `--everything`. Only the evaluation mode and effort may differ. A refusal fails this check. The [selection tests](../tests/selection.rs) also check the [text index](engine-architecture.md#text-in-rules) with unrelated labels, missing properties, aliases, denials, derived labels and competing readings. The [observations](journal.md#2026-12-30-register-roles) apply only to this delivery.

### Planted faults

```sh
python scripts/planted_faults.py
```

The script copies the repository, puts one fault at a time into a copy and runs the test that has to notice it. It fails if a test passes nevertheless, if the fault does not compile, or if the code to be replaced no longer exists. A change to such code therefore needs a change to the list.

### Measurement

```sh
cargo run --release --locked --example measure -- FOLDER [SHAPE...]
```

The program creates large invented collections in an existing folder and prints how long storing, opening and asking take. It also prints how many interpretations were selected and how many facts were looked at, and for the shape `cases` which share of each case file its questions select. These numbers do not depend on the computer. Observed results belong in the journal.

## Test layers of the temporal model

| Layer | Independent basis and assertion | Executable source |
|---|---|---|
| Semantic examples and rejection | Written case table, exact error categories, source retention, schema failures and validation of direct Rust inputs | [temporal_contract.rs](../tests/temporal_contract.rs) |
| Finite model comparison | Every nonempty subset and interval in fixed eight-year windows, checked against bitmasks or explicitly materialized sets | [model_space.rs](../tests/model_space.rs) |
| Justified transformations | Alternative permutation preserves possibility and the supplied order. Interval widening preserves permitted years. Equal possibility sets retain distinct temporal forms | [model_space.rs](../tests/model_space.rs) |
| Fixed file compatibility | Independently written expected results and frozen v1 input, checked before and after serialization | [reference_files.rs](../tests/reference_files.rs) |
| Actual process and filesystem | Isolated execution, replay of saved data, output channels, invalid input and preservation of existing files | [cli.rs](../tests/cli.rs) |

The model windows are 1–8, 1700–1707 and 9992–9999. Within each, all nonempty subsets and inclusive intervals are enumerated. Queries cover the window, available immediate neighbors and domain endpoints. Selected permutations are tested. The suite does not enumerate every ordering. Existing contract tests also query every year from 1 through 9999 for selected records. These finite checks do not establish behavior for every possible interpretation over the full domain.

Expected positive outputs are compared as structured values. JSON formatting and object-key order are irrelevant. Existing input or destination files are compared byte-for-byte when the guarantee is that the program leaves them untouched. The declared categories of errors are asserted, while the error text of the operating system is not.

## Regression references

[temporal-results-v1.json](../tests/fixtures/temporal-results-v1.json) contains the complete independently authored report for the original case at 1705. [snapshot-v1-source-fidelity.json](../tests/fixtures/snapshot-v1-source-fidelity.json) freezes additional v1 input with unsorted alternatives, boundary years, Unicode and significant whitespace. The latter was introduced with this strategy. It is not evidence of an earlier software release.

The test compares serialized data with the fixed input as well as comparing query results with fixed expectations. This prevents a writer and reader from passing by sharing the same lossy transformation. Input and output references must never be automatically regenerated from the production evaluator. A change to expected behavior needs its rationale in the owning contract and journal. A new version preserves earlier fixtures and either loads them under an explicit compatibility policy or rejects them by version.

## Mutation checks

[cargo-mutants](https://mutants.rs/) introduces code changes and observes whether the tests fail. Install the selected audit version and run from the repository root after the normal checks pass:

```sh
cargo install cargo-mutants --version 27.1.0 --locked
cargo mutants --no-shuffle --no-times --output target/mutation-audit
```

[The configuration](../.cargo/mutants.toml) scopes automatic mutations to the library in `src/` and passes `--locked --offline` to Cargo. The standard error-source chaining method is excluded because it has no declared historical-semantic guarantee. Error display remains in scope because CLI tests depend on reported error categories. The tool mutates scratch copies. Never run this audit with `--in-place`.

A caught mutant must compile and then fail a test. An unviable mutant that fails compilation supplies no detection evidence. A timeout is inconclusive and requires inspection. For a surviving mutation, determine whether it changes a promised behavior. Add an independently grounded test for a real gap, or document why the mutation is equivalent or outside the contract. Do not assert a universal coverage percentage from this audit. Its generated mutation set does not cover every conceivable semantic defect.

## Adding an operation

Before implementation, extend the relevant operation specification with its requirement ID, source passage or explicit project rationale, input/context boundaries, result meaning and failure categories. State an example and a counterexample with independently determined outcomes. Identify the equivalence relation used by each test and justify proposed properties such as monotonicity or commutativity for that operation.

Add bounded model comparison where finite enumeration is informative, fixed compatibility data when persistence changes, and process checks when the external interface changes. A discovered defect becomes a minimized permanent regression case. Update this document only when the procedure or evidence boundary changes. Record observed results and unresolved findings in the journal. Future agent integration replays recorded proposals as test inputs. Fresh LLM responses cannot serve as deterministic expectations.

## Requirement coverage and limits of the temporal model

| Requirement | Current evidence | Open scope |
|---|---|---|
| H01 | Exact source IDs, locators and wording survive evaluation and file reload | Historical source adequacy |
| H02 | Alternatives, intervals, singletons and boundaries retain distinct representations | Missingness, probability and historical calendars |
| H05 | A possibility query agrees with fixed and enumerated oracles | Operation chains and conditional execution |
| H08 | Frozen data and structured results survive JSON save/reload | Transactions, revisions, recovery and a storage engine |

[The Rust workflow](../.github/workflows/rust.yml) runs the normal checks on Linux and Windows. [The mutation workflow](../.github/workflows/mutations.yml) runs the bounded audit separately on manual invocation. Configuration alone does not establish a successful hosted run. The journal distinguishes actual local evidence from unobserved platforms.

## Website commands

Use Node.js 24 and npm. From the repository root:

```sh
cd site
npm ci
npm run check
npm test
npm run build
npm run check:links
```

Preparation hooks regenerate public content from canonical documents before development, checking and builds. Restart development after changing canonical documents outside the site. Content tests check source attribution and canonical cross-reference routing. The built-link checker inspects page landmarks, links, fragments and assets under `/ivory-kleio/`. Run the production build to completion before interpreting its result. [Plan](plan.md) records remaining website findings.

## Documentation checks

Check knowledge metadata, index coverage and repository-relative links after a refactor. Keep old anchors as short routes where public links already depend on them. Check the content map and website navigation when a canonical document is added or moved. Run `git diff --check`. Public files contain no machine-specific paths or unresolved private-vault links. Generated website Markdown remains ignored.

## Website review

[Website specification](website-specification.md) owns acceptance. Review the rendered entry, a reading page and the temporal case on narrow and wide screens, including keyboard navigation, focus, theme contrast, tables and search. A static explanation remains identifiable as such. A future executable browser adapter must agree with the Rust reference fixtures.

## Engine and harness evaluation

[Engine architecture](engine-architecture.md#checks) names the checks for the parts still to be built, and [Agent interface](agent-interface-specification.md#evaluation) how the translation of requests is measured. The [agent case](../research-artefacts/cases/agent-interpretation.md) requires recorded proposals, invocation context, formal validation and scholarly decisions. Repeated model calls are distinct activities. Comparative performance, usability and historical claims require separate source-based evaluation.
