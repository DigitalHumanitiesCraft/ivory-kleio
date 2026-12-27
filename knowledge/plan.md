---
title: Plan
project:
  name: Ivory KLEIO
  repository: https://github.com/DigitalHumanitiesCraft/ivory-kleio
method:
  name: Promptotyping
  url: https://lisa.gerda-henkel-stiftung.de/digitale_geschichte_pollin
template:
  name: Plan template
  version: "0.3"
  url: https://dhcraft.org/Promptotyping/templates/plan.md
status: active
language: en
created: 2026-09-05
updated: 2026-12-27
related: [engine-architecture, requirements-integration, specification, temporal-specification, research-methodology, testing, journal]
---

# Plan

This plan leads to the first native Rust engine for historical information, whose storage, indexes and question processing are our own. The [engine architecture](engine-architecture.md) describes what is built, and the [journal](journal.md) what has been done. The owner asked for this plan on 2026-12-27. Work on a milestone begins after the owner has agreed to it.

## Target state

The first native prototype is finished when

1. SQLite is gone, and every simulated crash and every changed byte leads to all confirmed commits or to a clear message,
2. all case files and random collections give the same answers from the native engine as from the evaluation of the whole collection,
3. in a program that keeps a database open, a question about one thing evaluates only a small part of a large collection, and after a change only the affected answers are computed again,
4. a researcher can use the database in natural language through at least two different harnesses, and can see the question that was actually asked,
5. one real source has been entered and questioned.

## Phases and milestones

| Phase | Milestone | Done when |
|---|---|---|
| Foundation | M0 Test bench | planted faults are noticed |
| Foundation | M1 Native file | the log passes its checks and SQLite is removed |
| Native processing | M2 Indexes | every search equals a plain pass over all records |
| Native processing | M3 Selection | answers are equal and little is read |
| Native processing | M4 Changes | only affected answers are computed again |
| Use | M5 Agents | two harnesses can use one database |
| Use | M6 Stagville | the page is entered, questioned and reviewed |
| Growth | M7 One pass | open choices that do not affect each other no longer multiply the work |
| Growth | M8 Size | measured decision about the next step |

The first native prototype consists of M0 to M6. M5 needs M1 only and can be built beside M2 to M4. The checks named below are defined in [Engine architecture](engine-architecture.md#checks).

### M0 Test bench

Entry condition. None.

- Extend the random collections of [evaluation.rs](../tests/evaluation.rs) by contexts, single values, numbers, dates, counts, complete records, withdrawals and replacements. The simple evaluation they are compared with has to learn the same. Whatever it does not learn is named in [Testing](testing.md).
- Compare the excluded combinations and their contradictions as well. At present the comparison skips them.
- Write down the known deviations that a comparison may show, namely two rules about one unknown number, and grounds that name more than needed.
- Settle the two decisions about the reference that are listed below.
- Write a generator for large collections with the shapes that the measurement of 2026-12-27 found to be slow, namely long chains, many open choices and very large collections.
- Add counters for records read and facts derived, because time alone depends on the computer.
- Measure the present SQLite version as the basis for comparison.

Exit condition. Each of the planted faults makes the comparison fail. They include an ignored contradiction, an ignored release and a missing premise.

### M1 Native file

Entry condition. The owner has agreed to the [layout and recovery](engine-architecture.md#log). M0 is not required.

- Write the simulated disk and the tests for crash, damage and hostile files first.
- Write the record form, then the log with lock, commit, opening and reading of earlier revisions.
- Add `verify`, which checks a file, and `export`, which writes a collection in the notation, so that no collection depends on one version of the program. The [notation](notation.md) first needs a way to write a quotation mark inside a text, and to add a trace to a source of an earlier commit.
- Export existing SQLite files before the change.
- Remove SQLite and its packages.

Exit condition. All checks of the log pass, planted faults in the order of writing are noticed, and all case files give the same answers after the file was closed and opened again.

### M2 Indexes

Entry condition. M1.

- Build the indexes in memory while the log is read.
- Add a search for claims and the question what rests on an interpretation.
- Replace the copy of the whole state that is made for every commit.

Exit condition. Every search equals a plain pass over all records, at every revision.

### M3 Selection

Entry condition. M2.

- Collect the records that can affect a question, and run the present evaluation on them.
- Record how much is selected in the case files and in the large collections.

Exit condition. Complete answers are equal for all cases and random collections. A question about one thing in a collection of independent things evaluates a number of records that does not grow with the collection. If the condition for giving up is met, the journal records it and the owner decides.

### M4 Changes

Entry condition. M3.

- Keep answers with the places that were searched for them.
- List the answers that a withdrawal or replacement affects.

Exit condition. After every step of random changes, kept answers equal new ones, and counters show that unaffected answers were not computed again.

### M5 Agents

Entry condition. M1.

- Add JSON output, a description of a database, a command that adds records, and the mode for entries of a machine.
- Write the guide for agents and try it in Pi, Codex and Claude Code.
- Write a list of requests in German and English with the expected questions, and measure the translation.

Exit condition. Two harnesses answer the same requests through the same commands without changes to the program. An entry in a person's name is refused in the machine mode, and the guide shows for each harness how to permit only this mode.

### M6 Stagville

Entry condition. M1. M5 is useful for entering the source and not required.

- Complete the [case file](../cases/basic-money.ivory) according to the [Stagville contract](../research-artefacts/cases/stagville-currency.md), and add further pages after comparing them with their images.
- Record what the model cannot express.
- Clarify the terms of reuse for images and transcription before more than short quotations are stored in the repository.

Exit condition. The entries are recorded with their state of checking, and the owner or a historian has reviewed the readings.

### M7 One pass

Entry condition. M3.

- Define the grounds of an answer independently of the order of derivation.
- Decide on a compact form of answers, because twenty independent choices have about a million combinations.
- Evaluate the permitted rules once, with the readings attached to each conclusion.
- Use the evaluation by combinations for all other questions, and as the reference.

Exit condition. Answers equal the reference on random collections. Constructed cases with twenty independent choices, which the reference refuses, give the answers stated beforehand.

### M8 Size

Entry condition. M3 and M4.

- Compare the native engine with the SQLite version from M0 on the same collections.
- Work on what is still slow within a single question. On present knowledge these are long chains.
- Decide whether indexes have to be kept on disk or a running program has to hold the database.

Exit condition. The measurement and the decision are in the journal.

## Status tracker

| Milestone | Status | Notes |
|---|---|---|
| M0 | done | 2026-12-27, results in the [journal](journal.md) |
| M1 | done | 2026-12-27, SQLite is removed |
| M2 | done | 2026-12-27, two planned indexes were not needed |
| M3 | done | 2026-12-27, results in the [journal](journal.md) |
| M4 to M8 | pending | Proposed on 2026-12-27 |

## Work beside the engine

- Continue reading the database research according to the [reading note](../research-artefacts/reading-notes/database-techniques.md) before claiming that anything here is new. Compare with PostgreSQL and ProvSQL.
- Remove the limit of the evaluation that two rules about one unknown number are treated as independent.
- Have a historian check whether the [case catalogue](../research-artefacts/cases/catalogue/README.md) asks what matters.
- Evaluate the primitive reconstruction by its additional explanatory or practical contribution. The funding proposal waits for reviewed cases.
- Review layout, navigation, search and keyboard use of the website on narrow and wide screens, and settle its publication as recorded in the journal.

## Open decisions

| Decision | Needed before | Proposal |
|---|---|---|
| Is the earlier temporal experiment retired? | none | Yes, after its case has been entered as a case file. The journal lists what has to be kept. |
| Which grounds are named if several are correct? | M7 | All minimal ones, up to the limit |

## Deviations

On 2026-12-27 the owner agreed to begin with M0 and M1, to the layout of the file, and to two changes of the reference. The first pass keeps recorded units, and alternatives of a machine bind a person only after adoption. No SQLite file with research data was known, so nothing had to be exported before the change.

On the same day the owner agreed to M2 and M3 together with the changes that the review of the architecture had proposed for them. With this the engine may answer a question that an evaluation of everything refuses because of its limits on work, while the reverse is an error. The planned indexes for ranges of numbers and for claims limited to a context were left out, because no search needs them.

The order of M2 to M4 is fixed, because each uses the previous one. M5 and M6 can move. A milestone is never reported as finished while one of its checks fails or was left out.
