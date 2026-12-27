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
  version: "0.4"
  url: https://dhcraft.org/Promptotyping/templates/journal.md
status: active
language: en
created: 2026-09-05
updated: 2026-12-27
related: [project, specification, plan]
---

# Journal

Entries record substantive transitions and the evidence behind them. Future work is maintained in [Plan](plan.md). The section below lists what is open for the next session, including incoming deltas awaiting integration.

## Open

- Milestones M0 to M3 of the [plan](plan.md) are finished. M4 and later await the owner's agreement. For M5 the [agent interface](agent-interface-specification.md) is drafted and names three open decisions.
- The user stories in the [specification](specification.md#epics-and-user-stories) are proposals of agents. Which historians are asked about them, and when, is open.
- Both conditions for giving up the selection need the owner's judgement, as the entry on indexes and selection explains. A realistic collection to judge the first one by is missing until M6.
- Whoever has released alternatives for their own view cannot be bound by them again. The owner decides whether a later adoption should do that.
- The evaluation itself is slow where very many claims meet, and the selection does not help there. Examples are a count over thousands of things, a rule that identifies everyone of the same surname, and thousands of alternatives that overlap in a chain. This belongs to M8.
- `log` receives an error type of its own when `script` is divided in M5.
- Whether the second possible difference between selection and whole collection is acceptable, described in the [engine architecture](engine-architecture.md#what-is-known-and-what-may-differ), is the owner's decision.
- Before a rule for records becomes stricter, a file that violates it has to be told apart from a damaged one.
- Two sets of documents could be reduced, which deletes files and therefore needs the owner's agreement.
  - The [design](design.md) and the [website specification](website-specification.md) could become one document `website.md`. From the design it would take fonts, palette, form of the controls and the note that the interface for agents needs its own design. From the website specification it would take the table of sections, the rules for the temporal example and the list for acceptance.
  - The temporal experiment could be retired with its [specification](temporal-specification.md), code, tests and workflow, once its case passes as a case file of the kernel. Its version policy, its rule against silent repair and its equivalence relations would first move to the engine architecture and to [Testing](testing.md).
- The GitHub Pages source and the selection of knowledge documents rendered by the Astro site await the owner's publication decision. The preparation script renders several files of `knowledge/`. The public address serves the README of `main` through the legacy branch build. Since 2026-11-18 a `_config.yml` on `main` excludes agent instructions, knowledge, research artefacts and the Astro sources.
- This branch lacks that `_config.yml`. A merge with `main` conflicts in the index, the journal and the specification. The user stories of `main` and its journal entry of 2026-12-25 are carried over here, so in the specification and the journal the text of this branch can be kept. Before the merge the exclusion list needs `src/`, `tests/`, `cases/`, `examples/`, `scripts/`, the Cargo files and `rust-toolchain.toml`, because the branch build would otherwise publish them.
- No scholar has reviewed the [core model](core-model.md) or the cases.
- The [Stagville currency contract](../research-artefacts/cases/stagville-currency.md) awaits the owner's review and is continued in milestone M6.

## Entries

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

### 2026-12-17 published pages checked

Requests to the public address returned 404 for `CLAUDE.md`, `AGENTS.md`, the journal and the index. The exposure recorded on 2026-11-10 is closed. The first case on a real source is prepared in hist-info-model as [Stagville case](https://github.com/chpollin/hist-info-model/blob/main/knowledge/03-examples/Stagville-Case.md). The owner adopted it on the same day. The undertaking is dormant, and the merge is taken up when work resumes.

### 2026-11-14 handoff inbox dissolved into the journal

By the owner's decision of 2026-11-14, Promptotyping repositories no longer keep `knowledge/handoff.md`, and the journal opens with what is open. The handoff inbox held only its empty state, so no item was carried over. The open Pages publication decision recorded in the 2026-11-10 entry now stands under Open. The action layer, contributing guide, index, plan and website specification route to the journal instead of the inbox.

### 2026-11-10 repository state review

The owner commissioned a maintenance review of the active repositories. The working tree was clean and `codex/temporal-prototype` matched its remote branch. The Rust experiment and the dissertation integration exist only on that branch. The local and remote `main` remain at the September website commit, and `main` is an ancestor of the working branch.

GitHub Pages currently builds `main` from the repository root with the legacy branch build rather than deploying the Astro output, whose workflow deploys only on manual dispatch. Requests to the public address returned the knowledge journal, the handoff inbox and `CLAUDE.md` as rendered pages. The Pages configuration was not changed. Its source and the selection of knowledge documents rendered by the Astro site await the owner's publication decision.

Astro diagnostics, the three content tests, the production build and the built-link check passed on Windows. The Rust checks were not run because this machine provides no Rust toolchain, natively or through WSL. The README no longer states a fixed number of core documents, since the index lists requirements integration as an additional one.

### 2026-10-15 integrated dissertation and requirement consolidation

The owner commissioned consolidation of the existing dissertation, hist-info-model and Ivory KLEIO. Chapters 1–7 of the published 2025 dissertation were read against the two requirement registers. The [source record](../research-artefacts/reading-notes/dissertation-requirements.md) identifies the consulted PDF. [Requirements integration](requirements-integration.md) now owns the complete R/H correspondence, passage locators, existing examples, evidence boundaries and specific open questions. The dissertation supplies the foundation; the primitive reconstruction and comparative gap claims retain hypothesis status.

The theoretical repository's current knowledge, navigation and manuscript outline were brought into agreement. The local knowledge model and operational contract retain distinct responsibilities. The source inventory now records the relevant dissertation analysis, while the other primary-source reading states remain unchanged. Historical fixture adoption and scholarly acceptance remain open. The Rust implementation and temporal contract were inspected for the mapping; their semantics were not changed.

Independent review checked source claims, identifier coverage, preservation of theory examples and the temporal implementation boundary. Integration repaired missing reverse correspondences and replaced an unverified DOI association with the published record/URN. Targeted checks cover every R/H identifier, both mapping directions, current knowledge links/anchors and code fences. The theoretical data validator, website content tests, Astro diagnostics, static build and built-link check pass. The pre-existing overlapping 404-route warning remains. No deployment or publication was performed.

### 2026-09-17 integrated deterministic testing and knowledge refactor

The project owner requested implementation of the deterministic test strategy and a refactor of the knowledge base. Separate GPT-6 tasks authored finite-model/reference tests and process tests; another task reviewed their oracles, contracts and document boundaries. The integration pass exercised the combined result.

The temporal contract moved from the general specification into [Temporal specification](temporal-specification.md) without losing its input, error, provenance or acceptance obligations. It now states determinism and the equivalence relation for each comparison. The general specification retains H01–H11, adoption criteria and a short `minimum-prototype` route. Its duplicate decision table became an ownership map. [Index](INDEX.md) identifies six core documents; website documents retain their separate purpose, and the handoff inbox contains only its empty state. Material descriptions remain in the corpus, cases and fixtures. No additional governance, data or verification document was justified by this experiment. Agent routing, contributing guidance, canonical cross-references and the website map/sidebar were updated together.

The command-line example became the Cargo binary `ivory-temporal` so integration tests can invoke the built process directly. Isolated temporary directories make those tests repeatable. Fixed v1 inputs and independently written structured expected results check both serialization and evaluation. The generated model tests enumerate all nonempty alternative subsets and inclusive intervals in the windows 1–8, 1700–1707 and 9992–9999, with selected permutations, neighboring queries and domain endpoints. Bitmasks and materialized sets provide independent oracles. Review corrected success-path CLI comparisons from bytes to structured JSON equality; unchanged input and protected destination files retain byte-preservation assertions.

Observed local evidence uses Rust 1.98.1 on Linux through WSL. All 31 tests passed, including 8 real-process tests, 4 finite-model tests, 3 fixed-reference tests and the existing 16 contract tests. Repeated runs passed with `--locked --offline`. Formatting and Clippy with warnings denied also passed. The generated domains contain 765 nonempty subsets and 108 intervals. The evidence is exhaustive within those windows and declared query sets, with selected orderings; it is not a proof over all interpretations of the full year domain.

Cargo-mutants 27.1.0 audited the configured library scope in scratch copies with an unmutated baseline. Of 20 generated mutations, 17 compiled and were caught by failing tests; 3 were unviable and supply no detection evidence. There were no surviving or timed-out mutations. The standard error-source chaining method is excluded from this audit's semantic scope. The report is reproducible under ignored `target/mutation-audit/`; its mutation set does not enumerate all possible defects. The normal cross-platform workflow and a separate manual mutation workflow encode the procedures. Hosted CI and native Windows execution have not been observed.

The website's type check and three content tests passed. Its complete production build produced the new temporal-contract route, search index and sitemap. The existing 404 canonical mismatch was reproduced and corrected in that page's head metadata to point to 404.html; the built-link checker then passed for 20 pages and 1000 local links/assets. The framework still warns about overlapping 404 routes. Visual/keyboard acceptance and publication remain open. This transition added no primary-source reading or scholarly acceptance.

### 2026-09-17 integrated temporal reference model

The project owner authorized implementation of the bounded dating experiment and the use of GPT-6 subagents. Implementation, contract-test authorship and conceptual/code review were assigned separately. The integration pass compiled and exercised their combined result. The existing temporal case supplied the semantic oracle; this work added no primary-source reading.

[Temporal specification](temporal-specification.md#data-contract-v1) now defines the versioned JSON shape, synthetic domain, rule identifier, result fields and errors. A single Rust crate implements raw temporal records, semantic validation and `could_occur_in_year`. The file-based example saves and reopens a snapshot and compares both records and complete results. The fixture retains the invented wording and locators of `CASE-TIME-001`. The compiler is pinned to Rust 1.98.1, and Cargo.lock fixes dependency resolution.

Independent review identified an unspecified integer representation boundary, Serde's positional-array decoding and an overly broad serialization-validation claim. The contract now states the signed 32-bit representation and distinguishes parser failures from out-of-domain years. The supported loader rejects positional arrays while preserving duplicate-field diagnostics. Both the contract and API documentation identify `Snapshot::from_json`, `Snapshot::to_json` and the query function as validated entry points. Generic Serde conversion remains structural. Focused rereview found these issues resolved.

Local evidence was obtained on Linux through WSL. All 16 contract tests passed, including the full finite year domain, singleton boundaries, malformed inputs and exact source preservation. Formatting and Clippy with warnings denied passed. The actual file example returned false for alternatives and true for the interval at 1705, with `round_trip_verified: true`. Additional CLI checks rejected invalid records, invalid queries including an empty collection, and missing input without creating an output. An existing destination remained byte-for-byte unchanged. Reopening a previously saved snapshot and processing a valid empty snapshot also succeeded. The website's three content transformation tests passed after its status text was updated.

The Rust workflow is configured for Linux and Windows, but hosted CI and native Windows execution have not been observed. The website production build and publication remain open. Evidence for H05 covers one possibility predicate; H08 covers a JSON round trip. General database behavior, historical adequacy and scholarly acceptance remain outside the verified result. The maintained specification, architecture, testing document, README and website source now describe that same boundary.

### 2026-09-05 integrated website source and session close

The project owner requested website implementation, then rejected the first preview's marketing presentation. The entry page was replaced with a neutral research specification describing purpose, scope, implementation status, documents and the temporal contract. The design brief now requires factual, precise language and excludes slogans and promotional feature blocks.

The website uses Astro and Starlight, self-hosted font packages, canonical Markdown generation, a corpus rendering and Pagefind search integration. npm scripts and a GitHub Actions workflow record its verification and manual publication path. The Rust kernel and harness remain unimplemented, and source reading states are unchanged.

The owner then requested a controlled session close, updated project Markdown and ACTIVE-WORK, and commits and pushes in both repositories. Type checking and content tests passed. The production build remained incomplete because the local Pagefind program failed to start. The built-link check additionally identified the resulting missing sitemap and a 404 canonical destination mismatch. Visual review and publication remain in [Plan](plan.md). Local task processes are stopped for closure.

### 2026-09-05 integrated documentation refactor

The project owner requested consolidation after the naming, harness, website and prototype discussion. The knowledge base now uses Ivory KLEIO consistently and separates scientific purpose, requirements, architecture, website content and design. The README and one-pager present the same maintained project scope. Private workspace project notes route to the public repository rather than maintaining a competing specification.

The temporal experiment now has a proposed input and operation contract, expected results and JSON round-trip criteria. The website brief defines staged learning paths, and the design brief records an unvalidated visual direction. Astro with Starlight and WebAssembly remain proposed technical choices. Reading states were preserved, and this transition adds no primary analysis or software implementation.

### 2026-09-05 integrated public repository

The project owner created the public DigitalHumanitiesCraft/ivory-kleio repository. Its empty remote was connected to the local research repository, and the existing history was published on main. The remote branch was checked against the local commit before the repository mapping and work position were updated.

### 2026-09-05 integrated public README

The project owner's request established an English README using the KLEIO expansion. The README now connects the research problem and objectives to the proposed kernel and agent harness, identifies the documentation foundation as the current implementation stage, and routes readers to the existing evidence and knowledge base.

### 2026-09-05 integrated research foundation

The project owner's proposal and follow-up discussion were distilled into the project, specification, architecture and research methodology. The working name is Ivory KLEIO. The owner authorized a public repository under DigitalHumanitiesCraft. Rust remains selected for the core, and an agentic research environment is represented as an architectural hypothesis. The initial source inventory records partial reading honestly. Synthetic temporal and agent-provenance cases make the first acceptance questions explicit.

The knowledge base follows the Promptotyping templates referenced in its headers. Original documentation uses CC BY 4.0 and project code uses MIT according to the owner's standing licensing instruction.
