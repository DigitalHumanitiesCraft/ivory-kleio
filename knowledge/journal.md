---
title: Journal
project:
  name: Ivory KLEIO
  repository: https://github.com/DigitalHumanitiesCraft/ivory-kleio
method:
  name: Promptotyping
  url: https://lisa.gerda-henkel-stiftung.de/digitale_geschichte_pollin
template:
  name: Journal template
  version: "0.7"
  url: https://dhcraft.org/Promptotyping/templates/journal.md
status: active
language: en
created: 2026-09-05
updated: 2026-12-30
related: [project, specification, plan]
---

# Journal

Entries record substantive transitions and the evidence behind them. The [archive](journal-archive.md) keeps the full wording of condensed entries. Future work is maintained in [Plan](plan.md). The section below lists what is open for the next session, including incoming deltas awaiting integration.

## Open

- The [core principle](specification.md#adr-08-occurrence-content-and-reference) is settled. Its [proposed representation](interpretation-result.md#proposed-representation-of-reference) and *AI Agency* remain proposals. The [revision checks](#2026-12-30-questions-across-revisions) leave the historical reference of the ambiguous entries open.
- M6 awaits [human review](plan.md#proposed-review-of-the-stagville-page). The [case contract](../research-artefacts/cases/stagville-currency.md#executable-case) distinguishes the tested operations from the proposed readings.
- The [agent interface](agent-interface-specification.md) still has three open decisions before M5.
- Complete the [inventory](../research-artefacts/corpus.csv) for works cited only in the [December review](../research-artefacts/reading-notes/initial-source-record.md#model-review). Check the 2020 Appendix II formulae against images and read the separate 1993 tutorial.
- The user stories in the [specification](specification.md#epics-and-user-stories) are proposals of agents. Which historians are asked about them, and when, is open.
- The criteria for giving up selection need the owner's judgement. The register comparison includes a broad query over a complete delivery. Typical research tasks and evidence about repeated use are still missing.
- Whoever has released alternatives for their own view cannot be bound by them again. The owner decides whether a later adoption should do that.
- The evaluation itself is slow where very many claims meet, and the selection does not help there. Examples are a count over thousands of things, a rule that identifies everyone of the same surname, and thousands of alternatives that overlap in a chain. This belongs to M8.
- `log` receives an error type of its own when `script` is divided in M5.
- The [aggregate example](engine-architecture.md#what-is-known-and-what-may-differ) tests the scope of an interpretation containing both a statement and a rule. Assess whether the two should be disputed separately in the research task.
- Before a rule for records becomes stricter, a file that violates it has to be told apart from a damaged one.
- Two sets of documents could be reduced, which deletes files and therefore needs the owner's agreement.
  - The [design](design.md) and the [website specification](website-specification.md) could become one document `website.md`. From the design it would take fonts, palette, form of the controls and the note that the interface for agents needs its own design. From the website specification it would take the table of sections, the rules for the temporal example and the list for acceptance.
  - The temporal experiment could be retired with its [specification](temporal-specification.md), code, tests and workflow, once its case passes as a case file of the kernel. Its version policy, its rule against silent repair and its equivalence relations would first move to the engine architecture and to [Testing](testing.md).
- The GitHub Pages source and the selection of knowledge documents rendered by the Astro site await the owner's publication decision. The preparation script renders several files of `knowledge/`. It leaves out the core model, the notation, the engine architecture and the agent interface, so readers of the website cannot open the documents of the prototype. The public address serves the README of `main` through the legacy branch build. Since 2026-11-18 a `_config.yml` on `main` excludes agent instructions, knowledge, research artefacts and the Astro sources.
- This branch lacks that `_config.yml`. A merge with `main` conflicts in the index, the journal and the specification. The user stories of `main` and its journal entry of 2026-12-25 are carried over here, so in the specification and the journal the text of this branch can be kept. Before the merge the exclusion list needs `src/`, `tests/`, `cases/`, `examples/`, `scripts/`, the Cargo files and `rust-toolchain.toml`, because the branch build would otherwise publish them.
- The [core model](core-model.md) and cases still await scholarly review.

## Entries

### 2026-12-30 Register roles

The [role case](notation.md#inspect-register-roles) asks which regesta have both `zeuge` and `rekogneszent` in the register. For each role one policy requires the entire field, the other accepts it as a token in a combined label. I evaluated both policies for each role across the complete pinned delivery. These are experimental search criteria. No decision identifies a person or establishes joint action.

With the whole field required twice I found 74 ordered pairs in 38 regesta. Allowing combined labels for the second role alone yielded 97 in 43, for the first alone 213 in 119 and for both 354 in 145. In the last set, 91 pairs used the same occurrence twice across 90 regesta. The remaining 263 pairs covered 131 regesta. In 14 regesta a single occurrence supplied the only pair. For this question in this delivery, unequal row names and unequal printed IDs selected the same pairs. The former comparison was possible and the latter certain.

The separate searches found 306 witness occurrences and 833 recognition occurrences under the token policies. I.29682 in R.368 has type `ort` and role `rekogneszent`. I retained the register reading. The classification needs source review. Withdrawing only the candidate link for I.2330 and R.210 in the trial removed the sole pair for RI IV,2,1 n. 208. The raw entry remained. Both inequality searches kept every finding and lost three relevant interpretations. Reopening the trial reproduced the earlier joint report.

The reviewer saw earlier coordination messages but no prior assessment of this case. I confirmed four gaps in the [check](testing.md#register-searches-by-role). The joint search could not test 109 witness occurrences in 83 regesta without the second role. Claim positions alone could point to altered statements. A missing change notice or loss of the withdrawn entry could pass, as could an added context. The revised check covers both single roles, resolves the statements, checks scope and operations, verifies the change notices and rereads the original entry. It rejected 15 altered reports and a case missing the witness rule for `zeuge rekogneszent`.

I also checked the CSV dialect separately. Every backslash preceded a quote. I converted those escapes to doubled quotes in memory for two other readers. PowerShell `ConvertFrom-Csv` discarded leading spaces in 284 register fields across `origLabel`, `label` and `comment`. With whitespace trimming disabled, .NET `TextFieldParser` agreed with the Python reference on every decoded field in both exports. The automated test still uses Python for both reads.

At `ebcf8c4` the standard search selected 1,751 of 82,719 available interpretations. All four combinations agreed with the CSV enumeration. The whole evaluation refused the open question and the combination allowing both tokens. A diagnostic copy counted 759,322 steps in the first round and 1,518,644 cumulatively in the second. Doubling the limit in a separate build reproduced the open report apart from effort and mode.

The [text index](engine-architecture.md#text-in-rules) lets the whole evaluation finish under the original limit of one million steps. Both modes returned the same evidence. The open question took 267,772 search steps on the whole database and 1,037,892 with selection, including the preceding selection pass. Both took 197,641 answer steps. The limit applies within evaluation. The counters exclude index construction and cannot establish elapsed time. The earlier saved answer differs only in effort. Strict reproduction reports the first difference at `/effort/search`. Keep that report with its original build.

In the small regression test, adding 250 unrelated labels had previously added 1,000 candidate visits. The new lookup keeps the count constant. A reviewer also identified extra visits when the entire property was absent. I reproduced two extra steps in each phase and restored the original counts by omitting those empty indexes.

### 2026-12-30 Explanations of saved findings

The [explanation command](notation.md#explain-a-saved-finding) reproduces the complete version 8 report before applying any display filter. It follows the original claim positions for each combination, including qualifications. The evaluator, database format and saved reports are unchanged.

I checked the [year study](#2026-12-30-competing-year-searches-in-the-register) against both complete CSVs. Counting a finding each time it appeared in a combination gave 756 instances across the eight original combinations and 326 each in the preview and the trial revision. I checked the triples, sets of grounds, claim positions, rule applications, bindings, interpretation authors, row contents and selected passages. I.6525 led to 1167 in all eight combinations. Four used the literal end date and four the editorial correction. Only the latter four survived in each trial. The actual revision alone named the withdrawal decision.

The reviewer had seen earlier coordination messages on M3. I reproduced both remaining objections. With three overlapping pairwise choices there was no compatible combination, and an explanation of a replacement omitted its original choice. The [tests](../tests/explain.rs) now distinguish incompatible choices from evaluated contradictions and follow replacements to their declarations. They also check withdrawal of the other member, repeated adoptions, nested reported statements and a changed trace outside the filter.

I repeated the requests of 471 older reports on 36 case files and checked the explanations of the newly generated version 8 reports against their structured evidence. The comparison covered 15,688 lines of findings, conditions, inputs and operations, including the proofs of contradictions, subtotals and refused sums. It checks the rendering. The historical conclusions remain open to review.

The first planted substitution of merged grounds for branch evidence survived the test. I added checks that exclude the other branch's claims and require exactly one set in each branch of this example. All three targeted faults then failed their tests. The Rust suite passed 297 tests. The two command line suites passed again after strengthening the assertions. Formatting, Clippy, documentation tests, the temporal round trip, Ruff and the website checks passed. The build again warned about the competing route for `/404`.

### 2026-12-30 Individual findings after a withdrawal

The [impact command](notation.md#inspect-individual-changes) lists the findings lost, gained or retained on different displayed grounds. It also shows retained findings with shortened lists. The revision comparison and the evidence format are unchanged.

I derived the expected triples and sets of interpretations separately from both complete CSVs and the [year policies](#2026-12-30-competing-year-searches-in-the-register). The union across eight combinations contained 126 triples. Setting aside `Columns.R.1750` removed 26 hits for 1177. Of the 100 remaining triples, 26 had different grounds. For I.6525 the textual reading still justified 1167. The preview and the change between revisions 3 and 4 on the trial copy agreed in every detail after the request line. Reversing the comparison restored exactly those hits and grounds. Setting aside all three column policies left the same 100 triples with different grounds for 63 of them. The counts describe retrieval. Dating an event requires separate evidence.

The reviewer had seen earlier coordination messages on the display limit. I reproduced two defects. A visibly changed but incomplete list counted only as incomplete, and a joint premise named `or` looked like a separator. Both counts now apply independently and each set has its own brackets. The [process tests](../tests/program.rs) also compare 34 independent ways with 34 branches that yield one merged outcome. Both intact files kept their byte contents. The normal opening procedure still writes a header.

I also checked both projections of the entire register at revision 3. I set aside each link to R.1830 for the twelve occurrences with two candidate targets. The question `find ?i where ?i candidate ?r` kept all 37,766 occurrences, twelve on changed grounds. Selecting both `?i` and `?r` removed exactly twelve of 37,778 pairs. The remaining pairs kept their grounds. I checked every listed change against the CSV matches. R.1831 remained a candidate for each affected occurrence. The experiment leaves identification open.

Both saved year reports reproduced. Formatting, Clippy, 293 Rust tests, documentation tests, the temporal round trip and Ruff passed. The two targeted faults in text rendering were detected, including substitution of merged grounds for those of each branch. The evaluator and file format were unchanged. The site checks, tests, build and link verification passed with the known competing route for `/404`.

### 2026-12-30 Competing year searches in the register

The [year study](notation.md#inspect-year-searches) uses the complete [delivery](#2026-12-30-regesta-and-register). I read the three regesta with [reversed endpoints](#2026-12-30-one-uncertain-day-in-a-calculation) in the CSV. The [case](../research-artefacts/cases/regesta-years.ivory) compares two ways to index each for retrieval. The readings are machine proposals. Calendar conversion plays no part in extracting literal year keys.

| Regest and field | Years from the endpoint columns | Search years from the selected passage | Register occurrences |
|---|---|---|---|
| R.1668, no. 1637, `date_string` | 1166 | 1166 and 1167, from Christmas through March in the heading | 7 |
| R.1750, no. D1717, `date_string` | 1177 and 1167 | 1167, following the explicit correction of 1177 | 26 |
| R.2604, no. 2522, `archival_history` | 1179 | 1179 and 1180, following the first of two datings cited in this field | 30 |

The read-only reviewer had seen earlier coordination messages on unrelated issues. The first version cited the whole field. In R.2604 that left the two datings indistinguishable as evidence for 1180. I checked the records and added source passages with explicit offsets. I also narrowed the check for surviving 1167 hits to the regest being revised. I.6512 and I.6525 share the printed ID `RI004-002-C000646` but cite R.1668 and R.1750 respectively. They can both lead to 1167.

R.1750 also mentions 1185 in `archival_history`. The commentary to R.3572, no. 3292, distinguishes the possible dates of a lost privilege from the mention of a witness in diploma 537. I.9748 and I.9749 share a register ID and point to D1717 and 3292 respectively. Only I.9748 belongs to the three-regest search. I found no basis here for assigning 1185 to the transaction in D1717. I checked the CSV records, without consulting the printed editions or original documents.

The eight combinations gave 63, 70, 89, 93, 96, 100, 119 or 126 triples of occurrence, regest and year. Each contained the same 63 register occurrences. Withdrawing `Columns.R.1750` on a copy left four combinations with 63, 70, 93 or 100 triples. The 26 entries for R.1750 lost their 1177 key and remained accessible under 1167. The search for R.1668 ran again because it looked up rules for the same property. Its findings and grounds were reused. The original wording remained available. The [preview](notation.md#inspect-year-searches) gave the same four sets of triples while leaving the database unchanged.

I compared the selected and whole evaluations before and after the withdrawal. Both agreed on findings, witnesses, relevant readings, alternatives, decisions and conflicts. The first selected search used 135 interpretations. The whole evaluation used 82,715. A separate probe changed the excerpt, author, choice, register occurrence, target association, field claim, branch set, year or bound text in nine copies. The [check](testing.md#register-searches-by-year) detected all nine.

The [complete delivery run](testing.md#complete-delivery) passed, including both register directions, revision, restart, reproduction and export. The retained database was byte-identical to the independently prepared study copy. Reopening verified three revisions with 124,076 records. Both the complete search and the preview reproduced on this file. The trial withdrawal exists only in the verification copy. A changed input, an existing database and coincident report and database paths were refused. Formatting, Clippy, 290 Rust tests, documentation tests, the temporal round trip and Ruff passed. The kernel and file format were unchanged. Website checks, tests, build and link verification passed with the existing route warning for the generated error page.

### 2026-12-30 One uncertain day in a calculation

The [calculation tests](../tests/calculations.rs) first returned an elapsed time of −365 to 365 days for one day in the Julian year 1700 subtracted from itself. The comparison of a reading with itself was only possible. Adding a reading of 2 or 5 to itself included 7. The [evaluator](engine-architecture.md#what-is-known-and-what-may-differ) now distinguishes a repeated operand from independent entries with the same range. The independent dates still allow the full difference. A first change also narrowed `span`. The existing [bounds case](../tests/rules.rs) specifies the outer interval, so I restored that behaviour.

The read-only reviewer had seen earlier coordination messages on other questions. I reproduced a loss of the binding when a unit was attached, and overflow in the square of an unbounded interval where the finite endpoint did not affect the result. A second calendar derived in the same round could leave a false conflict or an invalid proof beside an independent one. The [new cases](../tests/calculations.rs) compare a stated and a derived calendar. Mixed collections check identical and different outcomes under aliases and alternatives. The reviewer also identified overly broad expected results in two controls. The revised controls use independent choices. Dependencies across different expressions, separate bindings and rules remain [open](core-model.md#limits).

In a separate temporary experiment I enumerated all nonempty subsets of −3, −1/2, 0, 1/3, 2 and 5. For each of the four arithmetic operations I used one binding twice and two independent bindings with the same set. A Python calculation with exact fractions evaluated each pair on the diagonal or in the full Cartesian product respectively. The 504 questions agreed, including 64 gaps where the divisor could be zero. This check covers finite sets of points.

The [date experiment](testing.md#complete-delivery) keeps the complete delivery and its register. Among 3,582 regesta, 2,084 have equal endpoint labels and 1,495 have increasing pairs. In all 3,579 ordered cases the possible day minus itself gave zero. For equal endpoints both outputs use one distinct calculation. The first check expected two. I checked the separate variable bindings and the [witness contract](notation.md#follow-a-derivation) and corrected the check. It now verifies operands, results, bindings, claim positions, agents and the source trace. Six altered copies of reports failed on a wrong result, missing binding, inverted sign, changed agent, substituted trace or changed operand.

The remaining rows have decreasing structured dates. In R.1668 the labels are 1166-12-24 and 1166-03-05, in R.1750 they are 1177-08-29 and 1167-12-31, and in R.2604 they are 1179-09-20 and 1179-01-10. Together they have 63 candidate register links. The experiment retains the signed differences and constructs no range for these rows. The [delivery](#2026-12-30-regesta-and-register) is unchanged. The endpoint reading, calendar and year boundary are experimental assumptions. No date was emended or adopted.

The final [delivery run](../scripts/check_regesta.py) passed the date checks, both register directions, revision, restart, verification, reproduction and byte comparison of the exports. The existing counts agreed with the control run. Formatting, Clippy, 290 Rust tests, documentation tests, the temporal round trip and Ruff passed. An earlier run had also encountered a locked test executable during a rebuild. The complete rerun succeeded. The final [audit](../scripts/planted_faults.py) detected all 132 faults. Website checks, tests, build and link verification passed. Astro warned about competing routes for `/404` and generated the intended error page.

### 2026-12-30 Locating differences in saved reports

The [gift case](../cases/events-6-gift.ivory) at line 100 gave a reproducible failure. I rebuilt `06c4461`, recorded the question at revision 1 and replayed the saved report with the executable of the previous step. The only diagnostic said the report differed. The new [process test](../tests/program.rs) first failed on the missing location. The [comparison](notation.md#compare-revisions-and-reproduce-older-reports) now distinguishes an effort change from a changed source, claim or decision. File, checkpoint and report formats stay unchanged.

A read-only reviewer had received earlier coordination messages on another question. I reproduced both objections. A refusal replacing an answer hid all the former answer sections behind one notice of unexpected fields. A requester absent at the given revision could put arbitrary text on the terminal. The revised check recognises known sections that disappear and reports the requester field without echoing its contents. A diagnostic points out one difference per changed section. It cannot establish why the two runs differ.

I regenerated all 471 version 7 reports with the earlier build. Of these, 470 reproduced unchanged. The only differing section of the remaining report was `/effort/steps` with 132 stored and 125 recomputed. Editing that counter on a diagnostic copy restored equality. A temporary check removed sections from pairs of version 7 and 8 reports, preserving the request. The messages located all 16,124 removed sections. Replacing valid questions with invalid ones in separate copies made 14,236 sections disappear on recomputation. Their names were reported alongside the refusal.

I opened the two complete databases of the [assignment experiment](#2026-12-30-register-ids-and-their-supporting-occurrences) at revision 2. All 3,582 lists of IDs agreed. Reports for 3,580 regesta reproduced across assignments. Both other reports failed reproduction in both directions. Each diagnostic named all six differing sections. The decisions, excluded interpretations, grounds of the findings, relevant readings, search exclusions and rendered answer differed. For each reported location a separate lookup in the two JSON objects confirmed the difference. These trials test a change of evidence even where the reported IDs agree.

The complete delivery run before the review corrections agreed with the totals at `67fa49b`. The two-database check above used the corrected code. Formatting, Clippy, 283 Rust tests, documentation tests and the temporal round trip passed. The [fault audit](../scripts/planted_faults.py) detected all 127 planted faults, including four in the new diagnostic. Ruff and the website checks, tests, build and link verification passed.

### 2026-12-30 Register IDs and their supporting occurrences

The [reverse lookup](testing.md#complete-delivery) asks which register IDs cite each regest under a match of citation strings. The earlier witness check assumed a fixed register row and failed to locate the ID when the question fixed the regest instead. A second reader independently computed the expected counts from the complete exports. The reader had received earlier coordination messages about the project. I checked the counts against the two files.

The 37,778 candidate links yield 37,766 distinct pairs of regest row and register ID. Twelve pairs have two grounds each. There are 37 regesta with no matching citation and 168 with more than 32 IDs. The largest list has 250. The limit on displayed grounds applies to each finding separately. Three of the six pairs of identical rows are adjacent. The others are 2, 31 and 82 rows apart.

A separate temporary program read both exports and submitted all 4,096 assignments of the twelve ambiguous occurrences to exactly one of the two targets on the complete native database. It checked the two affected questions in each view, including 49,152 witnesses. Exactly 64 assignments preserve both sets of IDs. Each of the six pairs then has two ways to place one row on each side. In the other 4,032 assignments at least one ID disappears from one list. The [model example](interpretation-result.md#occurrence-identity) explains why this cannot decide historical reference.

The [delivery test](../scripts/check_regesta.py) asks the reverse question for each of the 3,582 regesta in two separate copies. In each copy twelve withdrawals changed just the two expected reports. The six IDs per target remained the same and their surviving witnesses changed sides between the two experiments. The earlier 75,532 register questions, challenge checks, citation replay and file checks also passed. All previously reported totals matched the run at `acfa903`. The two copies test one assignment each. The complete enumeration above is a separate check on the two affected questions.

A second review, also informed by earlier coordination messages, identified an error in the test. The requested withdrawals determined the expected surviving rows. Repeating an assignment under another name and omitting one withdrawal both went undetected. A modified claim and an extra branch also escaped the initial checks. An altered question on an empty result was detected through the change between revisions alone. I checked the row numbers against all fields of the equal occurrences. The strengthened check uses those positions independently, resolves the claim references and verifies the question even on an empty result. The first attempt expected no combinations where [one empty combination](../src/answer.rs) represents an unconditional result. Both full reverse scans and their checkpoint replays passed with the corrected expectation. The five altered cases were detected, including a wrong question repeated at both revisions. The unchanged control passed. Separate checks noticed 72 faults in witnesses and 12 changes to paired source rows.

### 2026-12-30 Applications and the identity of a conflict

Two readings omitted opposite names. Both proved the same statement with the same claims. The [binding tests](../tests/bindings.rs) first failed to distinguish the remaining names. Report version 8 gives the [applications](notation.md#inspect-a-rule-application) in each retained witness. The revision comparison detects a change of binding even with unchanged claims, findings and grounds. This leaves the native file and checkpoint formats unchanged.

The old conflict proof dropped B from A, B and C. B fixed the value for a at 4 and supplied a separate entry z. Only z contradicted the check in C. Removing B allowed the same rule to deny the statement about a using the lower bound of 3 to 4. Removing just the positive statement about z left no conflict. Reduction now checks the application used. A change to an unused binding no longer prevents a reduction. Requiring exact range equality also retained an unnecessary Friday restriction in the [fire case](../cases/quantities-3-fire.ivory). Both inputs and conclusion can widen as described in the [architecture](engine-architecture.md).

A filter on the lower bound could also admit 3 before a rule supplied the constraint 4. The direct constraint and both chains of derivation now agree. Waiting for all conflicting rules to settle made reciprocal date calculations exceed the limit. The check now distinguishes a calculated filter from a value named only for the conclusion. In a bounded recursive test both forms of the conclusion took two steps. The first attempt took nine with a name. An immediate conflict can still leave a longer explanation when another proof requires a missing intermediate fact. In a separate probe both versions kept A, B and C although a two-rule chain on A and C would suffice.

Two read-only reviewers received earlier coordination messages despite separate conversations. Their examples also exposed the grouping of older refusal causes. The [refusal](../tests/fixtures/refusal-v7.json) and [contradiction](../tests/fixtures/contradiction-v7.json) fixtures come from the executable at `06c4461`. Both reproduce and reject altered fields. Of 471 version 7 reports, 470 reproduced strictly. The [gift case](../cases/events-6-gift.ivory) at line 100 used 125 steps in place of 132. Changing only that counter in a diagnostic copy restored equality. A smaller reduction showed six steps becoming four when the redundant trial scan disappeared. The strict comparison remains in force.

A temporary check varied the restriction, fixed value, depth of derivation, record order and search mode. All 240 queries matched the expected comparison, including 144 conflicts. Another check enumerated all 64 directed graphs on three nodes without self-loops in both input orders and search modes. Independent path closure agreed in all 256 queries. All 1,344 witnesses could be rebuilt in order from the listed edges and 1,968 applications. These checks cover one filter and one recursive relation.

A further check put the filter in a choice with two possible readings, an unrelated statement and an optional alias. The expected exclusion was exactly the branch whose selected cost did not exceed the fixed value. Across 120 combinations of input values, aliases and order, both search modes gave the expected 144 exclusions and 96 surviving branches. Each exclusion could already be derived from the wider range and the rule.

All 471 current reports reproduced. A separate reader checked 2,236 occurrences of rule applications against the indicated rule heads for subject, property and polarity. It also checked the value for 1,166 heads returning a single variable. A further 199 applications gave question bindings. These counts include repetitions in branch and summary evidence. The checks covered 214 excluded combinations, 149 search paths and 2,778 calculations. They do not establish completeness of all proofs.

Overlapping Linux runs stopped before completion. During the first interruption several instances of the recursive limit test occupied most of the available memory. Later subsystem failures also occurred at lower load. No interrupted run counts as a pass. The evaluator now checks the [lower bound on a rule scan](engine-architecture.md) against the remaining step budget. A separate Linux run of `long_evaluations_end` on the intermediate build took 5.14 seconds with a peak of 1,120,788 KiB for the command. No general memory bound follows.

The Windows run used the pinned Rust toolchain in a temporary directory. Formatting, Clippy, 281 Rust tests including the catalogue and random selection comparisons, documentation tests and the temporal round trip passed. With seed `0x3038_2026`, a separate run of the [session comparison](../tests/session_changes.rs) checked five questions in each of 960 sequences against fresh queries. It recorded 16,633 commits, 1,530 refusals and 9,318 recomputations. Ruff and the website checks, tests, build and local links passed.

The first [fault audit](../scripts/planted_faults.py) stopped after recording 89 detections. A second run selected the remaining 34 faults by name. The combined sequence of 123 detections matched the catalogue exactly, including the seven new faults for rule applications, conflict checks, the step boundary and earlier reports.

The [complete delivery check](../scripts/check_regesta.py) now checks which row supplies each projected value and which rule application supports each experimental denial. All 41,348 source occurrences and 37,778 candidate pairs matched the CSV reference. There were 37 regesta without a match. The 24 challenges gave the expected conflicts. Withdrawing twelve links caused exactly 24 recomputations among 75,532 locality and date questions. The ordered reports reproduced after restart. A separate exercise with 27 registered questions preserved the derived citation for I.4966 on fewer grounds, then lost it after all links were withdrawn. The original wording and attribution remained accessible. The source stream stayed byte-identical. Replay, verification, export, reload, report reproduction and identical re-export passed. These checks leave historical identification open.

The [late reading checks](../tests/disputes.rs) again agreed in 160 comparisons with 20 restored sessions. All 15 ledger questions matched at revisions 3 and 4 after recovery and export. The [scholarly review](plan.md#proposed-review-of-the-stagville-page) remains open.

### 2026-12-30 Why a dispute enters a question

At `f860a36` a [late reading](#2026-12-30-recording-order-in-the-native-history) could bring a dispute into scope while the exact contradiction cited an earlier reading. The report listed all relevant IDs but left the connection implicit. The [new tests](../tests/disputes.rs) first failed for the missing connection, a choice, a product of six conditions and successive disputes. Version 7 shows the [search steps](notation.md#why-a-dispute-matters-to-the-question). A search can reach a denial of 2 when an interpretation asserts 1. The exact pass still finds no conflict in that case.

The [replay](../src/evaluate.rs) now retains a complete side even beyond the displayed paths. Tests check the full sequence of additions, a choice whose members were already present, replacement, duplicate declarations, release and recovery of the intervening events. Two read-only reviewers received earlier coordination messages despite separate conversations. Their objections led to checks on each of these cases, comparison of the paths in the [general selection test](../tests/selection.rs), and checks on polarity, certainty and grounds after withdrawal of a challenge.

An intermediate report repeated every declaration at every step involving the same choice. A temporary example declared one choice between two readings 256 times. Each of 256 separate disputes depended on the same member. The compact JSON for the search path occupied 458,527 bytes. Sharing one group reduced this to 20,534 bytes with the same 257 steps and all original declarations. This measures the explanation in that example only.

A temporary independent check enumerated all 64 simple undirected graphs on four interpretations. Each edge gave its endpoints opposite claims about a distinct property. Each of the 16 subsets could assert the queried statement. For each graph and subset, both input orders were tested with all readings present and with each single reading omitted. The expected scope consisted of the components reachable from the remaining assertions. A reachable edge predicted a contradiction. Both search modes agreed in 10,240 cases, 7,710 with a conflict. Each of 9,040 steps added the opposite endpoint of an edge already reached at one end. This check covers direct statements without rules or open choices.

A separate run repeated the late reading with 30, 31, 32, 33 and 64 positive readings, two insertion orders and two names for the new reading. All 160 checks recovered the expected answer and the connecting side where applicable. All 20 resumed sessions recovered the revision events and final report. The random comparison with seed `0x3034_2026` matched fresh queries across 960 sequences, 16,409 commits, 1,770 refusals and 9,049 recomputations. The ledger replay matched all 15 questions at revisions 3 and 4. The [human review](plan.md#proposed-review-of-the-stagville-page) remains open.

All 471 catalogue reports reproduced. The search paths agreed across both modes. A separate check rebuilt the relevant set for the 149 reports with paths. It checked the preconditions of 156 dispute steps, 36 choice steps and 27 steps involving a choice member. A further check covered 2,778 calculations and 214 excluded combinations. All 471 version 6 reports from `f860a36` reproduced. The [fixed version 6 report](../tests/fixtures/contradiction-v6.json) comes from that executable. A changed record position still fails strict replay. Earlier runs at `ed7569b`, `6c88542`, `64252fc`, `3d9eff2`, `4ffcd3c` and `ec4f7aa` yielded another 2,824 reports. The same 40 [step counts](#2026-12-30-counts-and-conflict-proofs-after-revision) failed strict reproduction. Substituting just the counter in a diagnostic copy made each comparison pass.

The [Regesta check](../scripts/check_regesta.py) asks two questions per experimental challenge on the complete delivery. An initial attempt to distinguish the questions by joining the UID still reached the denial directly, since the first pass retains failed conditions. Instead the experiment records which target the same hypothetical interpretation challenges, conditional on its UID. The question about this claim reaches the denial's premises first. A single step adds the original link and register reading. The direct question about the candidates already reaches both sides. All 24 challenges produced the expected paths and the same exact contradiction for both questions. A separate probe detected seven changes to the path, restored candidates or their grounds. The experiment leaves the historical reference of the entries open.

The [complete delivery](testing.md#complete-delivery) matched all 37,778 candidate pairs in both modes. Twelve withdrawals changed the expected 24 of 75,532 locality and date reports. Restoring the checkpoint recovered the ordered report stream. The derived citation for I.4966 first retained its value with fewer grounds. Withdrawing every remaining link removed the derived citation while all 41,348 source occurrences stayed byte-identical. Historical replay, file verification, export, reload, report reproduction and re-export passed.

Rust 1.98.1 under WSL passed formatting, Clippy, 274 tests, the doc test command and the temporal round trip. The [mutation audit](../scripts/planted_faults.py) detected 115 faults in the full run. A further mutation could not be applied because the new group list introduced a second matching line. Targeting the step list directly and rerunning that mutation detected the omission. A check against the final script confirmed coverage of all 116 distinct faults across both runs. Ruff and the website checks, tests, build and link verification passed. The native Windows build and hosted workflows remain untested.

The path records one sequence of enlargements by interpretation. It does not enumerate every possible reason for including a reading, resolve every intermediate binding or establish which historical claim is valid. The database and checkpoint formats are unchanged.

### 2026-12-30 Recording order in the native history

At `ec4f7aa` moving an adoption into the next commit left the final answer and its saved evidence unchanged. The [new test](../tests/recording.rs) failed because strict replay accepted the moved record. Version 6 of the [report](notation.md#follow-a-derivation) gives the revision and position of each cited record. Strict replay now rejects the moved adoption. The log and checkpoint formats stay the same.

The [correction](core-model.md#present-prototype) keeps the first digit region and cites a wider image. Its earlier date does not move it before the first reading in the database. The open view changes from 4 to 14. The editor continues to see 4 until adopting the correction. Rejected edits, historical replay, export, reopening and checkpoint recovery preserved the locations. Review exposed three gaps in the checks. The tests now require the exact result count, repeated releases after filtering an unrelated release, and the full set of expected records and withdrawals for each register question. The reviewer received prior coordination messages despite a separate conversation.

All 471 catalogue reports reproduced, including two refusals. An independent check looked up 9,132 displayed locations in the original commits and compared record kinds, IDs and event contents. Separate checks covered 2,778 calculations and 214 excluded combinations. All 471 reports issued at `ec4f7aa` reproduced. Across 2,353 earlier reports the same 40 [step counts](#2026-12-30-counts-and-conflict-proofs-after-revision) still failed strict replay. The first test run also exposed a reconstructed version 1 input that included the new locations. The test now uses the [original output format](../tests/fixtures/alternatives-v1.json) produced by the executable at `ed7569b`. The [version 5 input](../tests/fixtures/contradiction-v5.json) comes from `ec4f7aa`.

A separate run varied the [shared premise](../tests/disputes.rs) over 30, 31, 32, 33 and 64 positive readings, two input orders and two names for the late reading. Both search modes gave the expected answer across 160 checks. Adding the reading brought the dispute into scope. An unrelated edit left the result intact without recomputation. Withdrawal restored the positive finding. All 20 resumed sessions recovered the events and final report. The initial expectation that the new reading must appear in the conflict proof was too strong. A different reading can already establish the disputed claim. The check verified the actual opposing claims and their locations. The report lists the reading that connects the dispute to the question among the relevant interpretations. It leaves that connection implicit.

With seed `0x3033_2026` the comparison of retained and fresh answers matched across 960 sequences, 16,628 commits, 1,675 refusals and 9,255 recomputations. The ledger replay matched all 15 questions at revisions 3 and 4. [Scholarly review](plan.md#proposed-review-of-the-stagville-page) remains open.

For the [complete delivery](testing.md#complete-delivery), both search modes matched all 37,778 pairs. The check kept all 41,348 source occurrences, including 37 regesta with no matching reference. All 24 experimental challenges cited the expected records. Withdrawing twelve links changed exactly 24 of 75,532 locality and date reports. At both revisions the full set of expected records, positions and withdrawals matched for every question. Restarting reproduced the revision event and the ordered report stream. A separate probe detected all 64 omissions or altered positions planted in twelve replies. Withdrawing all candidate links preserved the source occurrences byte for byte. Historical replay, file verification, export, reload, reproduction and re-export passed.

Rust 1.98.1 under WSL passed formatting, Clippy, 269 tests, the doc test command and the temporal round trip. The [mutation audit](../scripts/planted_faults.py) detected all 113 faults. Ruff, website checks, tests, build and link verification passed. The native Windows build and hosted workflows remain untested.

### 2026-12-30 Counts and conflict proofs after revision

At `4ffcd3c` the [three earlier examples](#2026-12-30-evidence-for-rejected-combinations) passed. Further review and execution exposed limits in the same operations. A zero established under law contradicted a denial under custom. A second proof for one of two entries made their count depend on the name of a context. A trial removal made an ambiguous calendar unique and allowed a rule that could not explain the original conflict.

The [new checks](../tests/contradictions.rs) failed first. A first correction still hid the count when the question explicitly named the only common scope. It could also hide a denial in the second of two independently sufficient scopes. A narrower repetition limited a general zero, two names for the same thing required simultaneous occurrence, and the proof of a zero on a complete list omitted the constraint that excluded a recorded item. Withdrawing that constraint changed zero to one. The [count](engine-architecture.md#what-is-known-and-what-may-differ) now keeps the independent scopes and includes the grounds for the exclusion.

Checking calendars alone missed the effect of removing a price constraint. A price of 4 became a range of 3 to 4, enabling a new rule. Requiring a smaller proof to have been recorded already failed on the [gift](../cases/events-6-gift.ivory). Evaluation had stopped at the first conflict before applying a valid rule. The [reduction](../src/answer.rs) now checks the bindings of newly cited rules against the original combination. A real withdrawal can still allow a new proof at a later revision.

Two temporary comparisons assigned each of three distinct items a nonempty subset of three contexts. The first declared all three contexts disjoint. The second separated just the first two. Each tried positive and negative readings in two orders, directly and through a rule, on the selection and the whole collection. For the first comparison the intersection of the three subsets supplied the expected scopes. For the second comparison, the check enumerated all compatible sets meeting each subset and kept those with no smaller solution. Each comparison checked 5,488 replies, including the grounds for each scope. Of 1,372 collections per comparison, 696 and 144 respectively had no joint scope. All matched.

The [persistent check](../tests/contradictions.rs) introduces a proof in a different context after repeated claims and tests withdrawal and reopening. The [dispute checks](../tests/disputes.rs) exercise hidden paths. A separate temporary check added one last proof in the same context after 30, 31, 32, 33 or 64 claims, withdrew all predecessors and then withdrew that proof. Both input orders and both polarities gave the expected conflict, surviving proof and final denial across 160 replies and 20 restored histories. For the three original examples, a separate check varied the number of repeated claims over the same sizes and both input orders. All 120 replies matched the expected kind of contradiction or absence of conflict before and after the withdrawal of the decisive claim. The random comparison with seed `0x3032_2026` matched fresh queries across 960 sequences, 16,611 commits, 1,636 refusals and 9,432 recomputations.

All 471 current catalogue reports reproduced. An independent calculation checked 2,778 displayed operations and the evidence for 214 excluded combinations. Strict replay of 2,353 earlier catalogue reports across versions 1 to 5 reproduced 2,313 exactly. Eight per version differed only in `effort.steps`, one in the gift and seven in the [fire](../cases/quantities-3-fire.ivory). A diagnostic comparison substituted just that counter in memory and required every other field to match. The replay command still rejects each changed report. The data format is unchanged.

The [complete delivery](testing.md#complete-delivery) matched the CSV reference in both search modes for 37,778 candidate pairs. Thirty-seven regesta had no match. Withdrawing twelve links changed exactly 24 of 75,532 locality and date reports. The saved questions reproduced the changes and the ordered report stream. All 24 experimental challenges had the expected grounds. In a separate run, I.4966 first lost one ground while the derived citation remained. After withdrawal of all candidate links, the derived citation disappeared and the original reading remained. All 41,348 source occurrences were byte-identical. Revision replay, verification, export, reload, report reproduction and re-export passed.

Rust 1.98.1 under WSL passed formatting, Clippy, 266 tests, the doc test command and the temporal round trip. The [mutation audit](../scripts/planted_faults.py) detected all 109 faults. Ruff and the local website checks, tests, build and link verification passed. The native Windows build and hosted workflows remain untested. The ledger run matched all 15 registered questions at revisions 3 and 4 after export and restart. Its readings remain open for [review](plan.md#proposed-review-of-the-stagville-page).

The report cites one proof per excluded combination. A positive comparison on these collections cannot establish equivalence for all rule systems. Lists of grounds can still be shortened, and a matching prefix cannot certify that all grounds survived.

### 2026-12-30 Evidence for rejected combinations

The [version 4 report](../tests/fixtures/contradiction-v4.json) named two interpretations that conflicted. Each contained two claims. It gave no way to tell which claims led to the contradiction or which reported price the rule doubled. [Version 5](notation.md#follow-a-derivation) records one witness per excluded combination. The witness changes when another reported statement supplies the same price. With two exclusive readings, 3 + 3 and 3 times 2 both reach a denied value of 6. The same set of grounds excludes both combinations, each by its own calculation.

Review exposed a missing prerequisite. Two values of a single property stood separately under law and custom. Only a third claim put them in a common scope. The previous report named the values and the constraint but omitted the third claim. Repeating the question without that claim produced two findings. The [evaluator](../src/evaluate.rs) now includes the interpretations behind the qualifying claims before testing which readings can be removed. The [reduction](../src/answer.rs) keeps the proof that survives. In a separate case, removing one reading replaced a numerical conflict with a statement and its denial. The earlier calculation would have explained the wrong exclusion.

A second review found three further counterexamples. A disputed value could be reported as a denial because removing one interpretation also removed the constraint that blocked the denying rule. Reduction now preserves the original disjointness constraints even when they are stated outside the reported grounds. Two distinct names in a joint scope could appear reconcilable because a third name remained unidentified. Finally, a count of two entries in disjoint contexts contradicted an explicit denial of two. The count now reports a gap and the denial stands. This concerns a count in a joint context. It establishes no general policy for comparing different contexts.

An independent temporary check enumerated each triple of nonempty integer intervals in 1 to 3, in all six input orders. The first two intervals applied in separate contexts and the third in their joint scope. Empty set intersection predicted 684 contradictions among 1,296 trials. Selection and whole evaluation agreed with the prediction throughout. For each contradiction the stated grounds sufficed and removing any required reading dissolved the conflict. A separate check varied three names, the asserted differences between them and two record orders. All 432 cases agreed with the independently specified conditions for a conflict, including 228 exclusions. The [permanent tests](../tests/contradictions.rs) also cover identity, inapplicability, changes of proof under the same grounds and changes of reported input.

All 471 version 4 catalogue reports from `3d9eff2` reproduced, including two refusals. Earlier executables supplied 469 version 1 reports and 471 reports each for versions 2 and 3. All reproduced against the corresponding case files. The new catalogue reports identified 214 excluded combinations in 81 reports. The independent check resolved the claims, agents and reported inputs, counted each evaluated combination once and recalculated 2,778 displayed operations, including repeated witnesses. The catalogue supplied conflicts of single values and denials. Separate tests supplied the remaining kinds. The [revision comparison](../tests/session_changes.rs) with seed `0x3030_2026` matched fresh queries across 960 generated sequences, 16,638 commits and 1,599 refusals. The session recomputed 9,063 answers.

The [complete delivery check](testing.md#complete-delivery) now includes a separate trial with hypothetical challenges to the two proposed targets for every ambiguous register entry. The challenge names the target UID and denies the link by rule. Each of the 24 exclusions identified the challenge, the link and the extracted UID claim. Withdrawal restored the candidates. An unambiguous entry remained unchanged. A deliberately substituted column position failed the check. For I.4966 both search modes identified R.1830 in one trial and R.1831 in the other. The exported and reloaded database reproduced both reports at their original revisions. All source occurrences and the re-export matched. These denials are experimental assumptions and settle no historical reference.

The register comparison on the same build matched the CSV values and grounds for all 75,532 locality and date questions at both revisions. Withdrawing twelve links changed exactly 24 answers. Resuming the saved questions reproduced the event and the ordered report stream. After withdrawal of all 37,778 links, all 41,348 source occurrences were unchanged. The earlier revision, saved report and re-export matched.

Rust 1.98.1 under WSL passed formatting, Clippy, 257 tests, the doc test command and the temporal round trip. The [mutation audit](../scripts/planted_faults.py) detected all 103 planted faults. Ruff, the website checks, tests, build and link verification passed locally. The native Windows build and hosted workflows remain untested.

The report gives one reason for excluding each evaluated combination. It does not enumerate every conflict in it. The version 4 executable reproduced the original omission in the joint scope example. Version 5 rejected that report and successfully replayed the corrected one. The database file format is unchanged.

### 2026-12-30 Evidence for incomplete sums

The [subtotal checks](../tests/subtotals.rs) exposed three failures. Prices of 5 and 7 in mutually exclusive contexts produced 5 or 7 depending on the order of the entries. Equal subtotals lost their distinct calculations, both for two pages and for two readings of one page. A different reported price statement could supply the same 5 without a recorded change of witness. The [version 4 report](notation.md#follow-a-derivation) separates each contribution from membership, retains the outer bindings and identifies the rule or question at which the calculation stopped. The database format stays the same.

Further review found that a second proof of a price in a narrower context could hide that price and even a conflict of units. Repeated membership could also hide another price. The evaluator now checks the context hierarchy for repeated proofs. A separate example showed that the first entry's reference could eliminate a competing reference for the next entry. The evaluator checks the links independently under the common constraints of membership and amounts. Renaming the first entry to sort last leaves the ambiguity visible.

A temporary check enumerated all 384 combinations of three distinct entries, four amounts per entry (absent, zero, 5 or 7) and six orders. Both search modes agreed with the expected total, subtotal and missing IDs or absence of any usable amount. A [withdrawal test](../tests/subtotals.rs) checks 31, 32, 33 and 64 grounds in both orders. Beyond 32 the session marks the comparison as uncertain even when it detects the loss of a visible witness. The [dispute tests](../tests/disputes.rs) separately check whether an omitted path changes the answer.

All 471 version 3 reports produced by `64252fc` reproduced, including two refusals. The [fixed report](../tests/fixtures/subtotal-v3.json) fails verification after a change of subtotal. A temporary calculation over the version 4 catalogue checked 2,109 displayed steps, including repeated witnesses. All 54 additions over lists agreed with the amounts shown, including 11 subtotals. Arithmetic alone cannot verify the historical interpretation of the entries. Restoring the [ledger questions](../cases/basic-money.ivory) after a missed reply and export and reload recovered the three changed questions. All 30 reports across both revisions agreed with fresh evaluations.

The [revision check](../tests/session_changes.rs) ran 960 generated sequences with seed `0x3031_2026`. Across 16,510 commits and 1,702 refusals the registered reports matched fresh queries. The session recomputed 9,290 answers.

The run took 560 seconds in the local debug build. A diagnostic replay in eight groups isolated a slow case in round 540 (zero based). Seven groups finished within five seconds each. The diagnostic group containing that round reached its 90 second time limit. In the generated collection after commit 18, a rule derives another date by adding one year. Asking for all dates with `find ?x, ?d where ?x date ?d` reached `evaluation_limit` in about 42 seconds in both the current and preceding builds. Excluding `I13`, the interpretation containing that rule, returned an answer in under one second in both. The timings are diagnostic. The full run checks agreement even on refusals.

The [complete delivery](testing.md#complete-delivery) retained all 41,348 source occurrences after all 37,778 candidate links were withdrawn. In a separate copy the withdrawal of twelve links changed exactly 24 of 75,532 locality and date reports. Their fields and grounds agreed with the CSV comparison at both revisions. Restoring the checkpoint reproduced the event and the ordered report stream. The original revision, saved report and re-export survived the respective replay checks. These questions test links and their evidence. They do not adjudicate the ambiguous references or test the arithmetic of subtotals.

Rust 1.98.1 under WSL passed formatting, Clippy, 247 tests, the doc test command and the temporal round trip. The [mutation audit](../scripts/planted_faults.py) detected 95 faults in the main run and the additional fault that hides shortened grounds in the withdrawal test. Ruff, the website tests, build and link checks passed locally. The native Windows build and hosted workflows remain untested.

A missing entry lacks a unique usable amount under the reading. The report does not explain every cause of absence or enumerate proofs beyond the display limit. The older report formats lack subtotal witnesses. A report that depended on an erroneous answer can fail reproduction.

### 2026-12-30 Calculations in derivation witnesses

The [calculation checks](../tests/calculations.rs) first failed because the report listed operations in the rule but lacked operands and intermediate results. In the [rye case](../cases/quantities-5-rye.ivory) the converted total changes from 88 to 280/3. The two entries contribute once each. Including the third purchase leaves the same number as a subtotal in a gap. In the [plague case](../cases/quantities-6-plague.ivory) successive comparisons start at 0 and 270 respectively. The final bounds alone would lose the evidence for the first comparison.

Review exposed a cycle in which an additional rule changed the witness for a previously established fact. In the [reduced case](../tests/witnesses.rs), positions 1 and 3 of `Path` appeared alongside 0 and 2. Keeping the first witness removed the detour. The first compatibility run then disagreed with one earlier report. In the [chapel case](../cases/places-6-saint-gall.ivory) the weigh house at the north gate was unchanged, but claim 2 of `W2` had disappeared from the witness. Reproduction now uses the earlier choice for version 2. All 471 reports generated by `6c88542`, including two refusals, reproduced. The [fixed cycle](../tests/fixtures/cycle-v2.json) still fails verification if its witness is replaced by the current one.

Further counterexamples concerned the value being denied. Evaluating 2 + 2 identifies the missing payment of 4. Both a single recorded amount of 3 and a complete list can establish the denial. A complete list can also establish a count of zero. Each now preserves the addition. A separate test showed that adding half a day could display two identical dates in a strict comparison. The fraction now survives display and a shift by a year. A choice between the two instants keeps them separate. Old reports that omitted the fraction can fail the equality check.

An independent calculation in a temporary Python program checked the displayed operands and results across all 471 current reports. It used rational arithmetic for scalar values, endpoints for interval arithmetic and comparisons, and day ordinals for calendars. It counted Julian leap years separately and used the Gregorian ordinal for comparison. All 1,083 scalar or unit checks and 996 further checks agreed. These counts include a calculation repeated under different witnesses. Each rule position resolved inside its witness. Each of the 43 sums paired its operands with distinct item IDs. These checks can expose an incorrect operation on the given inputs. Only the separately specified examples test whether the system chose the right inputs.

The [revision comparison](../tests/session_changes.rs) was repeated with seed `0x3030_2026` for 960 sequences. Registered reports agreed with new evaluations after 16,638 accepted changes and 1,599 refusals. The session recomputed 9,063 answers. For the [ledger](../cases/basic-money.ivory), restoring the saved questions after withdrawing `Pairings` reproduced the three affected questions. All 30 reports at the two revisions matched fresh requests including the calculation entries.

Rust 1.98.1 under WSL passed formatting, Clippy, 236 tests, doc tests and the temporal round trip. The [fault audit](../scripts/planted_faults.py) detected all 88 changes, including loss of an operand, omission of calculated rules during selection and replacement of a direct witness by a cycle. The [boundary cases](../tests/disputes.rs) still gave the expected answers below, at and above the limit on displayed grounds.

The [complete delivery](testing.md#complete-delivery) supplied 41,348 source occurrences and 37,778 candidate pairs. Withdrawing twelve links changed exactly 24 of the 75,532 locality and date reports. Their values and grounds matched the CSV comparison at both revisions. Resuming the saved questions reproduced the revision event and the entire stream of current reports. These queries check the preservation of evidence across revisions. The arithmetic checks use the case catalogue.

The [report](notation.md#follow-a-derivation) records distinct calculations within each witness. It omits the sequence of every rule application, the bindings of variables that never enter a calculation or result, and a separate proof for a subtotal in a gap. The limits on [displayed grounds](engine-architecture.md#what-is-known-and-what-may-differ) still apply. The tests concern reproducibility under the supplied interpretations. They leave the historical adequacy of the assumptions open.

### 2026-12-30 Resuming registered questions

The [process tests](../tests/checkpoint.rs) initially failed because the session did not recognise a checkpoint. The [operation](notation.md#resume-questions-after-closing-the-database) now saves definitions at a revision. The caller retains the checkpoint separately. The database continues to store the historical records and the decisions about them.

In the synthetic sale, a charter and a letter name the same buyer. Rejecting the charter in one perspective and adopting it again left the buyer unchanged. Restoring the questions in a new process reported both changes to the grounds in that perspective. A later commit answered a previously refused question. The restored session continued to track new edits. Its read-only replay left the file byte-identical.

Review identified a gap in checking a format solely by writing and reading it with the same code. The [version 1 example](../tests/fixtures/checkpoint-v1.json) fixes the sale question, the editor's perspective, the omitted charter and the machine requester. A separate bitwise calculation of CRC-64/XZ used the hand-written canonical export of the sale and the compact JSON tuple of version, revision, history checksum and definitions. The test also rejects an unsupported version with a matching checksum. The fixture establishes compatibility for this example and makes no claim about a past release.

The [catalogue](../tests/session.rs) reproduced 1,238 reports across revisions. Restoring the registrations at revision zero gave the same events as the live session for each case. The tests also preserved an undecided comparison of shortened grounds. These checks use the same evaluator on both sides. A saved definition cannot establish which result an earlier build displayed.

In a separate process check, all 15 [ledger questions](../cases/basic-money.ivory) were registered together at revision 3 with their exclusions. The caller saved the checkpoint to a file, submitted a withdrawal of `Pairings` and discarded the reply. After export and reload, restoring the checkpoint reported one commit affecting the purchase count and both reference checks. Retrying the write at revision 3 failed as stale. All 30 reports at revisions 3 and 4 matched individual CLI requests. The check simulated a missed reply after a confirmed write. It did not interrupt a disk write.

A separate finite check used the same synthetic sale. At each of four steps the editor reversed the decision on either the charter or the letter. For all 16 sequences the expected grounds were the admitted readings minus the exclusions. The open view kept both. The five questions covered that view and the editor's view with neither, one or both readings omitted. All 64 revision events and 400 reports agreed with the independently computed sets.

The [complete delivery check](testing.md#complete-delivery) saved 75,532 locality and date questions on the full Regesta database. Removing one candidate per ambiguous register entry changed exactly 24 answers. A new process restored the questions after the edit. The event matched the live update and the ordered streams of all current replies had equal SHA-256 digests, including effort and attribution. A second full register run additionally required every field assertion to be certain and positive under the machine reading. Both revisions and the resumed reports passed.

The same executable preserved all 41,348 source occurrences after all 37,778 links were withdrawn. Replaying the original revision, checking the file, reloading the export and reproducing the earlier report passed. The second export matched byte for byte.

The local run in Ubuntu under WSL passed formatting, Clippy, 227 Rust tests and the temporal round trip. All 81 planted faults were detected across the 74 unaffected checks and seven checkpoint checks. Ruff, the website tests, build and link verification passed. The native Windows binary and hosted workflows remain untested.

The additional automatic audit targeted the checkpoint methods and the process tests. Of 18 mutations, 16 were detected and one failed to compile because `Checkpoint` has no default. The remaining variant rebuilt the current state from the log even when the checkpoint revision equalled the current one. Both branches evaluate the same revision and have no intervening commits in that case. The extra work lies outside the event counts. With this mutation in an isolated copy, all 1,238 catalogue reports at the saved revision matched their counterparts before restoration.

The final review added two cases. Histories with an identical last commit but different first readings failed the history check. A requester introduced at revision 2 could ask at that revision. Retrieving the report under that name at revision 1 failed as required.

### 2026-12-30 Sums by reference

The [operation](specification.md#a-sum-checked-against-a-reference) asks whether every selected entry can contribute once per purchase under a particular interpretation. The first [tests](../tests/reference_sums.rs) failed at the question syntax. Under the proposed Stagville readings, the answer now identifies four repeated targets and two incompatible units. After conversion it still identifies the same four pairs. Without the pairings it reports eight unresolved references. The evidence includes the positions of both links for each pair. The historical identifications remain open.

Review exposed three reproducible errors. An outer variable could admit a missing value into the membership test. The first pass overlooked a disjointness claim made separately from the amounts. Repeating a general link in a narrower context could change the result when an entry was renamed. The tests now require the same result after renaming, check redundant evidence for membership, amount and reference, and distinguish incompatible contexts from the result after withdrawing the exclusion.

Two revision tests failed before the comparison separated a refusal from its grounds. Replacing the sole justification now changes the reported evidence while preserving the cause. A matching shortened list leaves the comparison of support undecided. The check with 31, 32 and 33 independent links in both orders preserves the refusal. The display limit applies to listed grounds. Aggregates still choose one derivation per contributing part. These checks do not establish exhaustive provenance for every possible reading.

Both questions ran on the three revisions of the [page](../cases/basic-money.ivory) through the CLI. All six reports reproduced. The hypothetical exchange rate changed the relevant readings of the converted sum and left the four causes intact. Withdrawing the repeated unit added a gap to both reports. All 469 version 2 reports generated with `a83dda2` for the earlier catalogue reproduced, including two refusals.

For the [dispute check](#2026-12-30-disputes-beyond-the-displayed-grounds), a local enumeration extended the binary assignments to four through eight conditions. In both search modes the 496 complete cases gave a contradiction. Removing the middle condition from the support of the question gave a positive answer with the expected relevant readings in all 496 controls. With the new question in the generator, 960 sequences at seed `0x3030_2026` compared five session reports with fresh queries after each of 16,638 accepted and 1,599 refused edits. All 91,185 reports matched. The comparison used the same evaluator on separate stores.

An extra [evaluation](../tests/evaluation.rs) at `IVORY_SEED=30122026` failed its coverage check. All 69,768 comparisons agreed but only 490 combinations were excluded. The test now samples 5,000 collections instead of 2,500. The threshold remains above 500 exclusions. The evaluation and selection suites passed with the same seed.

Increasing the sample exposed a weakness in the [fault audit](../scripts/planted_faults.py). When the first pass skipped disputes, the old test failed only because it counted 426 exclusions. The larger sample met the coverage threshold even with that fault. The audit now assigns this fault to the [dispute tests](../tests/disputes.rs). All seven failed on the faulty code because the answers or conflicts differed from their independent expectations.

The final Rust run in Ubuntu under WSL passed 222 tests, formatting, Clippy, doc tests and the temporal round trip. The audit detected all 74 faults across the unchanged 69 checks and a repeat of all five affected checks after the sample change. The independent currency calculation and CSV reader check passed. The native Windows binary was not tested. No human assessment of the Stagville page follows from these runs.

The [complete delivery check](testing.md#complete-delivery) repeated the register experiment with this executable. All 41,348 source occurrences and 37,778 candidate pairs matched the CSV reference. Removing one candidate for each of the 12 ambiguous entries changed exactly 24 of 75,532 locality and date reports. The separate citation test for I.4966 retained its value on one ground, then lost the derived result after withdrawal of the remaining links. Its recorded wording and machine attribution remained accessible. The full trace stream was byte-identical. The register tests assess reference and revision. The monetary examples supply the separate evidence for addition.

Replaying the first revision, verifying the file and reproducing the saved report after reload all passed. A second export matched the first byte for byte.

### 2026-12-30 Stagville revisions

The [test](../tests/stagville.rs) starts twice from the same proposed readings of page 75. It checks eleven questions against explicit expectations and reproduces the earlier reports. Withdrawing Ditto alone changes three answers. The descriptions no longer give a total. S1 remains as a partial result and S2 to S4 lack a unit. The raw and converted sums give different gaps. The purchase count stays at four. Each of the eight entry links is checked separately.

Replacing the rate alone changes five answers. The description total, balance, tobacco description and S1 comparison change numerically. The converted sum still has no value and depends on a different rate. Its sixteen pairs of possible duplicates are unchanged. The [revision comparison](../src/revision.rs) initially flagged a change in gaps because two entries could trade places within a pair. It now compares possible identity symmetrically and preserves each report as recorded.

The S1 query subtracts the written dollar figure from the calculated value. The difference is 1/400 dollar at the proposed rate and −90321/1600 at the hypothetical rate. The former is within half a cent. The latter is a numerical discrepancy between two properties. It does not settle the reading. The [independent calculation](../research-artefacts/cases/check_stagville_currency.py) checks the figures in the [contract](../research-artefacts/cases/stagville-currency.md). Neither calculation verifies the transcription, currency attribution or identity of purchases.

The revised test caught a swap of the column links for S2 and S3 in a temporary copy. Counting purchases alone had left that case open. The test also checks the pairs remaining in each sum when the repeated marks no longer supply a unit. The raw query still includes the entries. The converted query has only the description of S1 to compare with the four columns.

In a separate temporary database the fictitious reader in the case adopted AsSlip, ColumnsRate and Conversion with stated reasons. That view returned only the emended valuation. The open view kept both valuations before and after the edit. The report distinguished the machine author, the requester and the adoption decisions. All three reports reproduced. This simulated adoption leaves human review open.

### 2026-12-30 Disputes beyond the displayed grounds

The [M3 comparison](#2026-12-27-indexes-and-selection) missed a wrong answer. At `aba3e7c`, Base supports a statement, each of 32 other readings presupposes Base and asserts a second statement, and another reading denies the second statement. Asked about the first statement, selection returned yes and the whole collection returned a contradiction. Both returned yes with 31 dependent readings. The first pass had treated any shared premise as sufficient after the 32nd path. No exception to equivalence was granted.

The [repair](engine-architecture.md#what-is-known-and-what-may-differ) checks hidden paths without enumerating their products. Three initial regression tests failed on the old code. The [extended set](../tests/disputes.rs) includes a rule with 64 possible paths and a second dispute unlocked only by the first. A separate counterexample changed the reported conflict from {X, Z} to {W, Z} when a shorter path arrived earlier. Both pairs suffice. Evaluation now processes interpretations by ID before limiting grounds. The log retains insertion order.

The [aggregate example](engine-architecture.md#what-is-known-and-what-may-differ) was reproduced with both search modes, with and without the purchase. Separating the rule and the statement into two interpretations kept the answer positive in both modes even with the purchase present. The [grouping of claims](core-model.md#present-prototype) therefore affects which conclusions a dispute can displace.

A separate local check varied which of two readings of each condition also supports the question. For five, six and seven conditions, it tried every binary assignment, then omitted the middle condition from the question's grounds. Both search modes found contradictions in all 224 complete cases and returned the positive statement with exactly the expected relevant interpretations in all 224 incomplete cases.

The CLI repeated the shared premise example with 30, 31, 32, 33 and 64 dependent readings. All ten new reports reproduced. The strict comparison rejected the three incorrect earlier whole-collection reports at and above 32 dependent readings and reproduced the other seven. The file format and the original reports remain unchanged.

The executable saved at `aba3e7c` supplied 469 version 2 catalogue reports, including two refusals. All reproduced. The separate run of 960 generated sequences again matched fresh queries across 16,440 commits and 1,652 refusals. The mutation audit caught all 65 faults after the M3 changes. After the Stagville fix it caught all three faults in the revision comparison and append code, including the new operand-order fault.

The final [register comparison](testing.md#complete-delivery) covered all 75,532 questions before and after the withdrawal of the 12 candidate links. Only the expected 24 reports changed after excluding the revision counter. Selection and whole evaluation agreed on the 37,778 candidate pairs. This run checks the supplied delivery. The synthetic disputes above test the display limit independently.

The local WSL run passed formatting, Clippy, 207 Rust tests and the temporal round trip. Ruff and the website tests, build and link checks passed. The native Windows build and hosted workflows remain untested.

### 2026-12-30 Claim evidence in answers

The [product goal](plan.md#target-state) requires a finding to be traceable to the operations used. An interpretation could contain two conversion rules and its ID alone did not say which one supplied a value. The [version 2 report](notation.md#follow-a-derivation) gives one witness for each displayed set of grounds and for each combination of readings. The witness identifies the statements, rules, constraints and reported content used. The existing interpretation records link these to their authors, premises and source traces. The author of a rule and the requester of a calculation can differ. The database format is unchanged.

In the complete Regesta database, the locality for I.4966 has two paths. One uses claim 0 of `Link.I.4966.R.1830` and claim 12 of `Read.R.1830`. The other uses the same positions for R.1831. Both links presuppose `Read.I.4966`. The register reading supplies no separate locality statement. The [earlier revision experiment](#2026-12-30-questions-across-revisions) shows why the value can survive the loss of one of these paths.

Review exposed two roles that a list of IDs conflated. A broad range can supply the context for a narrower value. A possible counterexample can weaken a denial based on a complete record. An initial implementation could borrow the first ground of an earlier condition or omit a qualification when the same input already supplied a value. Both failures were reproduced. The [tests](../tests/witnesses.rs) now require the qualifying evidence to be identified independently of the order of conditions.

The executable saved before the change at `ed7569b` generated 469 version 1 reports at the catalogue revisions, including two refusals. The new reader reproduced every original field. This tests backward compatibility on those questions. Version 1 cannot reconstruct a recorded claim position. The new witnesses leave intermediate variable bindings, execution order, alternative proofs of identical grounds and claim positions for contradictions and gaps outside their scope.

The [register check](testing.md#complete-delivery) compared 151,064 reports before and after the withdrawal of the 12 links to UID 134544. It checked direct claim positions against the field order in the original CSVs for every displayed ground. The impact remained confined to 24 questions. Repeating the 960 generated sequences described below gave 90,460 reports identical to fresh queries, including witnesses. These comparisons do not assess the historical validity of the interpretations.

The local Linux run on WSL passed formatting, Clippy, 198 Rust tests and the temporal round trip. All 61 planted faults were detected. Ruff and the website tests, build and link checks passed. Native Windows execution of the kernel and hosted workflows remain unobserved.

### 2026-12-30 Questions across revisions

The [session](notation.md#keep-questions-open) updates named questions after each confirmed edit. M4 tests whether the engine can keep an answer without repeating the exact evaluation and whether a researcher sees the loss of one of several grounds. The [complete delivery](testing.md#complete-delivery) remained the source of the historical test.

On a copy of the initial database, two questions for each of the 37,766 register rows asked for the locality and date strings of its possible targets. Of 75,532 questions, exactly the expected 24 entered a new search and exact evaluation after withdrawal of the 12 links to UID 134544. Each affected locality retained the wording Città di Castello and lost one ground. Each affected date lost the string `1165 November` and retained `1165 November -`. These paths share a register entry. Their number does not establish independent testimony or a historical date.

The initial delivery run read back the affected reports. A separate check on the full database then compared all 151,064 reports with the CSV values and expected grounds. The other 75,508 pairs of reports matched by digest after removal of the revision number. The [delivery script](../scripts/check_regesta.py) now includes this complete comparison.

The run checked all 41,348 occurrences and 37,778 candidate pairs. Each withdrawal followed 27 questions. These concerned the targets and wording of the 12 ambiguous register rows and an unambiguous control, plus the citation inferred for I.4966. Removing the 12 links to UID 134544 changed 13 answers. The inferred citation retained its value and lost one ground. Withdrawing all 37,766 remaining links changed 14 answers. The inferred citation disappeared. In each session only the changed questions entered exact evaluation. The 13 wording reports stayed equal apart from revision. Both citation reports matched fresh queries. The trace stream was unchanged. Verification, replay at the earlier revision, export, reload and reproduction passed.

Across 24 generated sequences, a separate store gave the same 2,155 reports after 385 accepted and 46 refused edits with five questions per step. Of 1,925 question updates following accepted edits, 260 entered exact evaluation. The rest include validation refusals. A separate run in a scratch copy of `tests/session_changes.rs` with seed `0x3030_2026` and 960 rounds matched all 90,460 reports after 16,440 accepted and 1,652 refused edits. The case catalogue reproduced 1,232 reports across its revisions. These comparisons use the same evaluator and can miss shared errors.

Review exposed five boundaries. A validation refusal can change before any search. Reordering the same combinations leaves their conclusions intact. A new denial can widen selection without changing the exact inputs. A long chain can exceed the first pass limit before exact evaluation. A reported statement can add a ground beyond the displayed 32 without changing the visible answer. Regression tests cover each distinction. The last case now appears in `uncertain_grounds`. A [later test](#2026-12-30-disputes-beyond-the-displayed-grounds) examined the separate M3 comparison limit.

Local checks under Linux on WSL passed formatting, Clippy, 185 Rust tests and the temporal example. Cargo found no documentation tests. Tests detected all 57 planted faults. The [session example](notation.md#keep-questions-open) reproduced both intervals. Ruff and the website checks passed. Native Windows execution of the kernel and hosted workflows remain unobserved.

### 2026-12-30 Native revision and evidence

The owner commissioned implementation, testing and evaluation against the [product goal](plan.md#target-state). The [commands](notation.md#inspect-and-revise-a-result) now expose the original occurrences, append one checked revision, compare questions and reproduce saved reports. The CSV reader prepares a native script. The Rust kernel stores the records and evaluates the questions.

The [complete delivery check](testing.md#complete-delivery) used the same two [pinned exports](#2026-12-30-regesta-and-register) as the earlier in-memory comparison. The first revision occupied 61,534,208 bytes. All 41,348 decoded rows and their addresses matched. Both evaluation paths returned the expected 37,778 pairs and their displayed grounds. All 37 regesta without an incoming candidate remained present. The [counterfactual views](#2026-12-30-reference-revision-check) gave the expected surviving pairs. Withdrawing all links removed the target-derived citation for I.4966 while the register reading remained. The trace output was byte-identical. Revision 1 reproduced the original list. File verification and reloading the export preserved all records.

In a separate copy of the complete database the editor withdrew just `Link.I.4966.R.1830`. The two questions below illustrate [question-relative content](specification.md#adr-07-occurrences-and-new-content).

| Question | Before | After |
|---|---|---|
| `find ?x where I.4966 candidate ?r, ?r field_locality_string ?x` | Città di Castello via both regesta | Same answer via R.1831 alone |
| `find ?x where I.4966 candidate ?r, ?r field_date_string ?x` | `1165 November` and `1165 November -` | Only `1165 November -` |

These are strings in an editorial export. The result establishes neither two historical dates nor a place of action. The two paths share the same register occurrence. A surviving path need not be an independent witness.

On the initial database the locality query selected 5 of 79,126 interpretations. Both JSON reports reproduced and agreed on every field except evaluation mode and effort. Separate invocations took 3.33 seconds with selection and 7.34 seconds over the whole collection. For all candidate pairs the respective observations were 27.89 and 10.98 seconds. These single runs include reopening, index construction and output, with other checks running at the same time. They justify measuring narrow and broad queries separately. They do not establish a general speed ratio.

The report tests exposed lost grounds on agreement, omitted calculations in rule heads, incomplete references to reported speech and comparisons of truncated lists. The revised tests check these cases and distinguish a change of choice records from a change of combinations. The [M3 limit](engine-architecture.md#what-is-known-and-what-may-differ) remains open. The reported operations describe expressions. A full history of model calls and authenticated attribution remain outside this check.

Rust 1.98.1 on Ubuntu under WSL passed formatting, Clippy, 172 tests, documentation tests and the temporal round trip. The catalogue reproduced 467 answers and two refusals after JSON serialisation. The planted fault run detected 51 of 51 faults. The four additions also failed as expected after binding report creation to a stored revision. Python 3.12.3 ran the local checks. The converter kept distinct copies with identical bytes and refused malformed replacements without changing the prior output. Ruff and the website checks passed. The hosted workflow and native Windows execution of the Rust program were not observed.

### 2026-12-30 Reference revision check

The editor checked both [complete exports](#2026-12-30-regesta-and-register) in memory. Both input hashes matched the edition profile. A source address combined the file hash with the logical CSV record number, header counted as 1. The check compared addresses and every parsed field with a separate read of the CSVs, and checked row positions and identifiers against the edition's generated regesta and occurrences. This tests one fixed delivery.

Exact citation matching produced 37,778 candidate pairs. Every register row had at least one candidate. Of the 3,582 regesta, 37 had no incoming candidate. All remained in the comparison. The following views simulated changes to candidate availability without asserting any historical identification.

| Candidate pairs retained | Pairs | Register rows without a candidate |
|---|---:|---:|
| All | 37,778 | 0 |
| Exclude UID 134544 for the ambiguous citation | 37,766 | 0 |
| Exclude UID 134545 instead | 37,766 | 0 |
| Exclude both | 37,754 | 12 |
| Exclude all pairs across the delivery | 0 | 37,766 |
| Restore the original set | 37,778 | 0 |

All 41,348 source addresses and their field values survived every comparison. The two single exclusions left different targets for exactly the same 12 rows, while every other row retained its candidates. Restoring the initial set reproduced every candidate list. Counting distinct field tuples would lose six register occurrences. Recovering occurrences through surviving links alone would lose all register rows in the empty view.

The test checks the separation of source positions and candidate links. It establishes neither which regest a row denotes nor how the native kernel stores grounds, rejections or historical revisions. No database import or historical adjudication took place.

### 2026-12-30 Occurrence content and reference

The owner accepted the proposal through Mission Control. [ADR-08](specification.md#adr-08-occurrence-content-and-reference) distinguishes occurrence, content and reference. Identifications are grounded, revisable interpretations. Even the rejection of every identification preserves the occurrence and its provenance. [ADR-07](specification.md#adr-07-occurrences-and-new-content) continues to govern comparison of content.

### 2026-12-30 Regesta and register

The owner asked for a coherent historical corpus used as a whole. For [model review](plan.md#material-for-model-review) the editor selected the complete local Regesta Imperii IV,2 delivery. This is a structural comparison of both exports. No source material was imported into the kernel. No original document or individual historical identification was verified.

The editor read both CSVs under `pipeline/source-material/` in the local edition at revision `29939a5` with its `edition_io.read_csv` reader. The SHA-256 values match `pipeline/generated/profile.json`. The inputs are `RI_004-002-ReggBarbarossa.csv` and `RI_004-002-RegisterBarbarossa.csv`. The first has 3,582 unique UIDs and 3,581 distinct citation strings. The second has 37,766 rows, 11,484 distinct register IDs and 37,760 distinct combinations of all parsed fields.

Matching `regestaIdentifier` to `identifier` gives one candidate for 37,754 rows and two for 12. The latter are exactly the six pairs of equal rows in the entire export. All refer to `RI IV,2,2 n. 1520a`. Regesta rows 1830 and 1831 share that citation. Compare register rows 4966 and 4968, counting the header as row 1. The editor checked all source row numbers, register IDs, citations and match states against `pipeline/generated/occurrences.jsonl` and the ambiguous positions against `aggregations/join-issues.csv` in the same directory. The [interpretation](interpretation-result.md#occurrence-identity) leaves their historical relationship open.

### 2026-12-30 Occurrences and new content

The owner's decision in the original wording was “jedes vorkommen mit eigener provenienz erhalten. neuer gehalt ist immer relativ zur fragestellung.” [ADR-07](specification.md#adr-07-occurrences-and-new-content) settles this distinction. The [comparison procedure](interpretation-result.md#comparing-contents) remains a proposal. Equal wording alone establishes neither shared origin nor independent confirmation.

### 2026-12-30 Scope of the M3 comparison

The [plan](plan.md#m0-to-m3-finished) now distinguishes the completed checks from the [open question](engine-architecture.md#what-is-known-and-what-may-differ) above the limit in [MAX_REASONS](../src/evaluate.rs). The [comparison](../tests/selection.rs) checks outcomes, conflicts and relevant interpretations. The later observation about the lists establishes neither a wrong finding nor an agreed exception.

### 2026-12-30 Source criterion and limits of the case checks

Project curation and distillation for the model review. The editor and a second reviewer found the older human interpretation requirement still guiding the project overview. [ADR-06](specification.md#adr-06-source-derivation-defines-historical-information) records the owner's existing decision. The [variant](interpretation-result.md) now leads with the alternatives and examples. The [reading record](../research-artefacts/reading-notes/initial-source-record.md#september-2026-record) separates the early search from subsequent readings.

The editor checked the review against [the case](../cases/basic-money.ivory), [differences](../src/script.rs) and [view selection](../src/view.rs). Q3 tests a missing answer. Q5 distinguishes temporary exclusion from recorded withdrawal. Holding R3 fixed after changing R1 isolates the calculation but calls for renewed assessment of R3. [Testing](testing.md#prototype-acceptance) now states which explanations the case checker compares. The [plan](plan.md#m6-stagville) distinguishes repeated questions in M6 from automatic identification in M4.

A further reviewer found that an arbitrary comparison set could make an old transcription appear newly recorded. The [comparison](interpretation-result.md#comparing-contents) now uses recording history for first occurrence and an explicit baseline for content. Both reviewers could see previous coordination messages.

### 2026-12-30 Transformation and meaning

The [source comparison](../research-artefacts/reading-notes/initial-source-record.md#transformation-and-meaning) distinguishes a recipient learning something, an output becoming input and the preservation of a sign structure. The [variant](interpretation-result.md#comparing-contents) separates production history from content comparison. An earlier rule inherited source status through a whole record, including an assumed calendar. The proposal follows the specific contribution instead. The [review of the ledger](plan.md#proposed-review-of-the-stagville-page) maps the next case to the human checks still required. No definition of novelty or case reading has been adopted.

### 2026-12-30 Source derivation and AI participation

The owner decided that historical information derives directly or indirectly from a broadly understood historical source. This includes AI transcriptions and extractions before human review or adoption. The content must derive from the source. A misreading can meet that condition, a hallucination cannot. The [variant](interpretation-result.md#definition-and-evidence) preserves the earlier definition and distinguishes production history, evidential validity and adoption. It records AI participation while leaving the theoretical interpretation of agency open. The decision concerns the criterion. The proposed calculus and the executable contract retain their previous review status.

### 2026-12-30 Interpretation result variant

The later rounds imposed a strict order on production inputs, separated derivability under assumptions from evidential support and distinguished a conditional date from an unconditional date calculated in a hypothetical view. Missing origin data now limit the interpretation of an empty projection.

The [separate proposal](interpretation-result.md) distinguishes a historical result from its production and supporting arguments. The first reviews challenged communicative intent as a prerequisite and separated a statement from its use as a premise. Cross-review exposed the difference between uncertainty today and possibilities perceived in the past. Further review separated auxiliary assumptions from historically qualified results, tied input descriptions to individual results, made substitutions explicit and limited conclusions from empty sets of views. Reviewers worked in separate sessions but could see earlier proposed formulae. At that stage the general definition was still open.

### 2026-12-30 Research direction

The owner adopted the [project title and goal](project.md) and the [research sequence](plan.md#research-sequence). The engine uses its own notation throughout. The owner commissioned an improvement to the native prototype. The historical readings and the general model still need scholarly review.

### 2026-12-30 Sums and their evidence

The evaluator used to report a present amount in an incompatible unit as missing. Its subtotal could depend on which amount came first. It could also give a subtotal when items might coincide. The [sum contract](core-model.md#when-a-sum-is-justified) now excludes both results. The [Stagville case](../research-artefacts/cases/stagville-currency.md#executable-case) tests valuations separately from purchase identity. Its remaining limits prevent acceptance of M6.

On the Linux toolchain the locked tests, formatting and Clippy passed. The full fault run detected the omitted lookup for a sum as well as the earlier faults. The expanded case also passed with the full suite and the independent arithmetic check. The [source reading](../research-artefacts/reading-notes/initial-source-record.md#model-review) includes the KLEIO manual and records the limits of the text extraction.

### 2026-12-27 session closed

- Trigger: the owner's order to curate and distil everything and to close cleanly.
- Decided: nothing of M5 was begun, because the owner has not agreed to it.
- Changed: remaining remarks of the review on wording and on the [website specification](website-specification.md) are worked in. Outdated statements about this prototype in the repository hist-info-model are corrected there. The remark that the acceptance of H05 asks for a text and not for behavior is left to the review of the requirements, because the requirements are not adopted.
- Evidence: commit `ceabdb7` and the hosted checks of it on Linux and Windows, which passed together with the planted faults

### 2026-12-27 condensed the entries of 2026-09-05 to 2026-12-17

- Starting state: `acae37a`
- Range: the eleven entries from 2026-09-05 to 2026-12-17, which describe the time before the prototype.
- Changed: eleven entries copied to [journal-archive.md](journal-archive.md) with unchanged wording and folded into two milestone entries here. The entries from 2026-12-25 on are unchanged.
- Evidence: the script that moved them compared each entry with the archive before it changed the journal.

### 2026-12-27 knowledge checked against the program and distilled

- Trigger: the owner's commission to curate and distil the knowledge base.
- Found: README, website pages and proposal still called the native engine unbuilt, and the README asked for a C compiler. The engine document claimed a test with files of random bytes that does not exist. Checks were described in two documents. Nine addresses of templates led nowhere.
- Found: the seven user stories written on `main` had been compared with no program. Tried with the command line, two are met, four partly and one is not. A question for 1705 is denied for "1700 or 1710" only if someone has recorded that the event has one date. A sum over several names is refused until someone has recorded that they differ. [A case file](../cases/stories.ivory) keeps the questions.
- Decided: an agent separated the use through agents from the engine document, because it answers another question and changes at other times. The decisions of the owner and of agents since 2026-12-27 stand as ADR-01 to ADR-05 in the [specification](specification.md#decisions). Both can be revised.
- Corrected: the statement of 2026-12-25 that all stories are unmet because no kernel exists. The specification gives their present state.
- Changed: [Agent interface](agent-interface-specification.md) is new. The [engine architecture](engine-architecture.md#what-a-change-of-the-evaluation-requires) states what a change of the evaluation requires. The [plan](plan.md) keeps the finished milestones as results only.
- Found: an agent without knowledge of the reasoning compared the documents with the code. It found among other things that rule 7 of the core model omitted who can release the alternatives of a machine, that the engine document claimed a search by ranges and contexts, that a sum over uncertain names was called refused although it gives a gap, and that the requirements for M5 could not be decided. These were checked in the code and corrected.
- Found: more than 32 sets of grounds can make the list of relevant interpretations differ between selection and whole collection. The owner agreed to one difference only, the one about limits. This second one is therefore open.
- Evidence: `cases/stories.ivory`, all addresses in the documents requested once, tests of the case files, the selection and the evaluation, type check and content tests of the website

### 2026-12-27 indexes and selection

The owner agreed to M2 and M3 and to the first four proposals of the review. A commit now changes the state in place, releases and decisions have a position of their own, the evaluation receives only the interpretations that count, and `narrow` is divided into its exact and its coarse form. The case files give the same answers as before.

A question now evaluates only what the indexes select for it. The following times were measured on one computer with invented collections, once each, so they are rough. Selected is the number of interpretations that the evaluation received.

| Collection | Question | Before | Now | Selected |
|---|---|---|---|---|
| 20,000 interpretations about families | one family | about 400 ms | 0.2 ms | 2 |
| 10,000 pairs of names | one person | 84 ms | 0.2 ms | 1 |
| 1,000 commits with one claim each | one claim | 3.3 ms | 0.1 ms | 1 |
| Register of 10,000 persons, about 60,000 interpretations | birth of one person | not measured | 0.2 ms | 9 |
| 10,000 things | a count over all | about 20 s | about 20 s | all |

In the register all persons are connected through descent, and the number selected is the same for 100, 1,000 and 10,000 persons. Opening takes longer, because the indexes are built then. For the pairs of names it takes 77 instead of 37 ms. Storing 1,000 single commits took 0.7 seconds in one measurement and 7 seconds in a later one, although the code for storing had not changed in between. A small program that only synchronises a file needed 3.3 ms for each synchronisation at that later time, and every commit needs two. The difference therefore lies in the disk.

The case files show the other side. They are small and closely connected, and half of their questions select more than 68 percent of all interpretations, while 43 percent matter for the answer. A tenth of the questions selects at most 16 percent. The plan names two conditions for giving up the selection.

- A typical question selects more than a third. This is true of the case files and not of the register. The case files hold little beside what their questions ask about, and the register is invented, so neither settles the question.
- Equal answers need exceptions for single cases. Every correction is a general rule about names, units, contexts or choices, and none refers to a case. But more than ten such rules had to be added, because each of them had been overlooked, and further ones cannot be excluded.

The comparison on random collections found the first ones. The generator was then widened to nearly everything the notation can say, and three quarters of its first runs failed. Two agents who did not know the reasoning of the author searched for wrong answers, the second one with a generator of its own. That agent also proposed to require that everything an answer rests on was accepted by the search, and not only looked at. This check now runs in all tests and found further cases, among them some where the answers were still equal. The last comparison with that generator asked about six million questions and found no difference. The generator itself is not part of the repository.

Most of the cases have the same form. An open choice is settled by a contradiction, and the contradiction rests on a second name of a thing, a unit or a context that nobody had asked about.

The comparison also questioned the simple reading of some rules in the kernel. A number or a date is never the same as a thing or a text, a missing value is the same as nothing, and a complete record says nothing about a number as if it were a thing. The [core model](core-model.md) states these rules now.

A long chain of claims could end the program, because the search called itself. It now keeps a list of what remains to be done. In an unfavourable small collection the search took seconds where the evaluation took milliseconds. Its limit now depends on the size of the collection, and in the examples of the review it costs a few hundredths of a second at most.

`ivory ask` has the option `--everything`, which evaluates the whole database, so that anyone can check an answer. All 46 planted faults are noticed. In earlier runs several were not, and tests were added for them.


### 2026-12-27 test bench and native file

The owner agreed to begin with M0 and M1 and to change two rules. An unrelated contradiction no longer takes away an answer when the question leaves a unit open, because the first pass keeps recorded units. Alternatives put forward by a machine bind a person only after adoption. No case file gave a different answer afterwards.

The simple evaluation used for comparison was written anew and now knows contexts, numbers with units, years, single values, counts, complete records, withdrawals and replacements. It found three errors in the kernel, which the earlier comparison could not see.

- A replacement of a withdrawn interpretation did not take its place in alternatives.
- If the occasion of a count was only possible, the count itself became a range although it was exact. Sums and complete records had the same error.
- A single value recorded for one context could deny something in a context declared disjoint from it.

Sixteen further seeds then showed no deviation. Random records found a fourth error, an open range of dates that was written in a way that could not be read again.

The native file replaces SQLite, whose packages are removed. `rusqlite` had been the only dependency that needed a C compiler. The tests of the file revealed an error in its first draft. The checksum at the end of a commit covered the head together with the checksum of the head, and such a checksum no longer depends on the head. Two of the first planted faults passed. One was then given to the test that covers it, and one test was made stricter. All faults are noticed now.

Two agents who did not know the reasoning of the author then read the code. The one on the file found among other things the following, and all of it was corrected.

- After an unknown outcome, a reopened file could show a commit that a later power cut still removed. The newest header is now written again on opening and no longer only before the next commit. This changes the agreed rule that opening writes nothing.
- A crash while the first commit was being written could leave a file that was called damaged, if creating it had also failed. The simulated disk now covers this case and a program that ends while the power stays on.
- A sparse file could make the program reserve any amount of memory. Commits now have a greatest length.
- A calculation with very many nested steps ended the program. It is now refused while it is read.

The other one judged the architecture and advised against a rebuild. Its proposals stand under Open.

The website could not be built since the reading note on database techniques was added, because the content map did not name it. The map is corrected. Type check, content tests and pages pass locally, while the search index could not be built, because the local installation lacks the program for it.

The same collections were measured on one computer with both versions, once each. Asking takes the same time, because the evaluation is unchanged.

| Collection | SQLite: stored, opened, size | Native file |
|---|---|---|
| 20,000 interpretations about families, one commit | 182 ms, 102 ms, 8.0 MiB | 166 ms, 81 ms, 1.3 MiB |
| 10,000 pairs of names, one commit | 89 ms, 45 ms, 4.0 MiB | 82 ms, 37 ms, 0.7 MiB |
| 1,000 commits with one claim each | 1.5 s, 161 ms, 0.3 MiB | 0.9 s, 18 ms, 3.9 MiB |

The native file was measured again after the corrections, and the additional writing on opening made no clear difference. Small commits need more space, because each fills a block of 4096 bytes. The faster opening of many commits presumably comes from no longer copying the state for each of them. Counting 10,000 things took 22 seconds in both versions, because every two of them are compared. That is a further shape to be considered in M3.

### 2026-12-27 native engine decided and planned

The owner decided that the aim is a native database technology, and that historical information shall not be modelled on top of an existing database. This supersedes the decision of the same day to hand storage to SQLite. The [comparison with SQL](../research-artefacts/sql-comparison/README.md) gave no reason for storage of our own, and the decision rests on the aim of the research. The owner also asked that tests and deterministic checks are considered from the beginning, and that the database can be used in natural language through any harness, for instance Pi, Codex or Claude Code.

The SQLite version (commit 754b2a3) was measured on invented collections to find out what limits it. Several measurements ran at the same time on one computer, so the times are rough.

| Collection | Question | Result |
|---|---|---|
| 20,000 interpretations about independent families | one family | 0.6 seconds, of which 0.2 for opening |
| 200,000 interpretations of the same kind | one family | refused at the limit for facts |
| 3,000 groups of three identified names | one group | 17 seconds, 0.2 after a correction |
| 10,000 such groups | one group | stopped after 25 seconds, 0.5 after a correction |
| Chain of 80 links with a rule for chains | first links | 1.7 seconds, after 0.2 for 40 links |
| 12 independent choices | a count over all | 0.4 seconds |
| 14 independent choices | the same count | refused at the limit for combinations |

Reading and storing were not the bottleneck. The program derives everything for every question. The delay with identified names came from a loop over all pairs of names, although only names that are already connected can matter. The loop was replaced on the same day. All case files gave the same output before and after. The [design](engine-architecture.md) therefore puts the selection of what a question needs before indexes on disk.

Two agents who did not know the reasoning of the author then reviewed plan, design and knowledge. Their findings led to a precise rule for recovery and to corrections in several documents.

Two agents had designed the engine independently, one from the file and one from the evaluation. Both kept the present evaluation as the reference. The second one found that the grounds of an answer depend on the order of derivation, which was confirmed by an example. A third agent read [twelve works](../research-artefacts/reading-notes/database-techniques.md) on related techniques.

Two further agents examined the knowledge of the repository and its relation to hist-info-model and the private notes. Corrected were statements from the time before the kernel, the state of the requirements, which now stands in the [specification](specification.md) only, a condition on alternatives that the kernel neither checks nor needs, the limits of the evaluation, and differences between the Stagville contract and its case file. A check for the condition on alternatives was tried and withdrawn, because the random comparison showed that dependent alternatives are already evaluated correctly.

### 2026-12-27 storage handed to SQLite

After the comparison with SQL the owner decided to use an existing database for storage and to develop only the evaluation. SQLite replaces the text file, as described in [Architecture](architecture.md). Records, notation and evaluation are unchanged, and all cases give the same answers. Files of the earlier format cannot be opened and are created again from the case files.

The built program was stopped at 94 random moments while it stored commits. Every file that could be opened held complete commits only. One had been stopped while it was being created and was refused as no database.

The new packages were read before they were first built. Only `libsqlite3-sys` runs a build script, which copies files and calls the compiler. The advisory database OSV listed nothing for the new packages. It listed three advisories for `serde_json` 1.0.151, which concern raw values and maps with boolean keys. The prototype uses neither. An advisory for `rustix` concerns extended file attributes, and that package only serves the tests on Linux.

### 2026-12-27 kernel rebuilt after independent cases

The owner asked the agent to set its own aim. The aim was a collection of difficult historical cases that any database should be able to answer, written without knowledge of the code, which the kernel either passes or visibly fails, and the same cases in an ordinary database. Five LLM agents wrote the [catalogue](../research-artefacts/cases/catalogue/README.md).

The first kernel could not express most of them, because it had no rules and kept dates, amounts and transmission in separate modules. It was replaced. Rules, identity, single values and complete records are now claims with an author, and an answer is given for each combination of open readings that can hold together. A [notation](notation.md) for records and questions replaces the cases written in Rust.

The [comparison with SQL](../research-artefacts/sql-comparison/README.md) shows that a relational database can answer the ten cases tried, once a general evaluation has been added to it. The prototype therefore has its value in the evaluation, and an own storage engine remains unjustified by these cases.

Two independent reviews, one of the code and one from outside, found wrong answers despite passing tests. Among them were a "no" although nothing was known, a second claim lost after a comment, a denial by completeness although the recorded date could not be read, and two missing values treated as one value. Each was corrected with a test. The outside review compared many random collections with a simple evaluation of its own. After the corrections and the addition of one new rule to that evaluation, collections without contexts showed no deviation. With contexts, deviations occurred only beside contradictions, which the model reports for a combination as a whole.

A third reader compared the case files with their descriptions. No answer was wrong, but some questions and readings were missing without a comment, and two results had been entered instead of derived. Both are corrected. Single faults were also put into copies of the code at random places. The tests noticed most of them, and tests were added for missed faults that change an answer or a message.

### 2026-12-27 general kernel prototyped

The owner widened the scope from currencies to historical information in general and commissioned a tested, cleanly modelled prototype. [Core model](core-model.md) proposes five parts, namely trace, statement, interpretation, context and relation, and keeps kinds of value outside the kernel. The earlier decision to let the kernel wait for the historical cases is thereby superseded. The Stagville figures serve as the expected answers of the money case, and the other nine cases are invented.

An independent LLM reviewer without the author's reasoning read contract, code and tests. It found among other things that a second replacement brought the first version back into force, that premises from other sources counted as witnesses, that a replacement escaped the exclusion of what it replaced, and that a doubt about a unit removed the figure as well. These were corrected with tests. Two behaviours were kept and stated in the contract. A replacement that falls with a premise still replaces, and all directly cited traces count as witnesses.

Faults inserted by hand into kernel and values before the review were noticed by the tests, after three missing tests had been added. The complete automatic mutation audit has not been run on the new modules. The local run used a stand-in for the test dependency `tempfile`, because the temporary toolchain on this machine could not link it. The hosted workflow runs the unmodified project.


### 2026-12-27 first contract on a historical source drafted

The owner asked how to develop a database for historical information in Rust and commissioned the first step as a draft. `CASE-STAG-001` states six entries, five readings and five questions with expected answers on page 75 of the Stagville blotter. An LLM agent compared the entries with the page image. No person has verified them. The arithmetic is recomputed by a script beside the case. No operation was implemented, and the readings are not adopted.

The contract places a comparison with existing database systems before the kernel. The approaches recorded so far in hist-info-model are mainly ontologies, graph and document models. Database research on uncertainty and lineage has not been read for this project.

### 2026-12-25 integrated epics and user stories

The project owner ordered epics and user stories in Scholar-Centred Design for every specification. An agent turned the three user workflows of the [specification](specification.md#epics-and-user-stories) into US-01, US-04 and US-06 and added stories for requirement candidates that had none. The requirement that the interpretation of a natural-language request be visible in the proposed operation moved unchanged to the operation requirements.

All stories are proposals and unmet, because no kernel exists. The two personas are inferred from the application context and the objectives, since the repository records no conversation with a historian. Requirement candidates, minimum prototype and reading states are unchanged. The website build was not run.

### 2026-10-15–2026-12-17 Dissertation, publication and first real source

- Found: `main` and the working branch had separated. The Rust experiment and the integration of the dissertation existed only on `codex/temporal-prototype`. GitHub Pages built `main` from the repository root and served the journal, the handoff inbox and `CLAUDE.md` as pages.
- Decided: the owner commissioned the consolidation of the dissertation, hist-info-model and this repository. [Requirements integration](requirements-integration.md) holds the correspondence of R and H since then. The reconstruction of primitives and the claims of a gap compared with other approaches keep the status of hypotheses.
- Decided: by the owner's decision of 2026-11-14, Promptotyping repositories no longer keep `knowledge/handoff.md`, and the journal opens with what is open.
- Decided: the owner adopted the Stagville case in hist-info-model as the first case on a real source on 2026-12-17.
- Corrected: an unverified association of a DOI was replaced by the published record and its URN.
- Changed: a request on 2026-12-17 returned 404 for the agent instructions, the journal and the index at the public address. The exposure recorded on 2026-11-10 is closed.
- Evidence: [source record of the dissertation](../research-artefacts/reading-notes/dissertation-requirements.md), full wording in the [archive](journal-archive.md)

### 2026-09-05–2026-09-17 Foundation, website and temporal experiment

- Decided: the working name is Ivory KLEIO. The owner authorized a public repository under DigitalHumanitiesCraft. Rust was selected for the core, and the agentic research environment is an architectural hypothesis. Original documentation uses CC BY 4.0 and project code MIT according to the owner's standing licensing instruction.
- Decided: the owner authorized the bounded dating experiment, whose contract stands in [Temporal specification](temporal-specification.md), and requested the deterministic test strategy.
- Rejected: the owner rejected the first preview of the website for its marketing presentation. The [design](design.md) has required factual language since then.
- Rejected: additional documents for governance, data and verification, because the experiment did not justify them.
- Corrected: a review found an unspecified representation of integers, a decoding of positional arrays that nobody had intended, and an overly broad claim about validation. A second one replaced the comparison of successful output byte by byte with a comparison of its structure.
- Found: of 20 generated mutations of the temporal library 17 compiled and were caught, and 3 did not compile. No mutation survived.
- Evidence: full wording in the [archive](journal-archive.md)
