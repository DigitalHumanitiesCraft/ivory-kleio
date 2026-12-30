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
updated: 2026-12-30
related: [engine-architecture, agent-interface-specification, requirements-integration, specification, temporal-specification, research-methodology, testing, journal]
---

# Plan

This plan leads to the first native Rust engine for historical information, whose storage, indexes and question processing are our own. The [engine architecture](engine-architecture.md) describes what is built, and the [journal](journal.md) what has been done. The owner asked for this plan on 2026-12-27. Work on a milestone begins after the owner has agreed to it.

## Research sequence

The order agreed on 2026-12-30 governs the work. Milestone numbers identify technical checks and remain stable.

1. Review the [core model](core-model.md) together. Compare the [dissertation starting point](project.md) with the [source derivation criterion](interpretation-result.md#definition-and-evidence). Examine the role of context in direct and indirect derivations. For each distinction, record a source example, a counterexample and the answer expected before inspecting the code. Check which production links, grounds and decisions change when a reading is corrected.
2. Complete [Stagville](../research-artefacts/cases/stagville-currency.md) in M6. Check the image, the proposed readings and all five questions, including the two independent changes in Q5. Distinguish two records of one transaction from two transactions of equal value.
3. Give agents access in M5. Check natural language translation separately from execution and scholarly adoption.
4. Implement M4. When a reading changes, check both the value and its grounds. An independent derivation may preserve the value.
5. Compare equivalent questions and evidence in separate experiments. Measure modelling effort, silent errors, traceability, revision behaviour and execution cost. No comparison system is a runtime dependency.
6. Test M7 and M8 on larger collections. Check which distinctions generalise to disputed identities, dates in correspondence and competing event reconstructions. Record where a domain rule suffices and where the kernel needs to change.

## Target state

The first native prototype is finished when

1. SQLite is gone, and every simulated crash and every changed byte leads to all confirmed commits or to a clear message,
2. all case files and random collections give the same answers from the native engine as from the evaluation of the whole collection, unless the latter exceeds its limits,
3. in a program that keeps a database open, a question about one thing evaluates only a small part of a large collection, and after a change only the affected answers are computed again,
4. a researcher can use the database in natural language through at least two different harnesses, and can see the question that was actually asked,
5. one real source has been entered and questioned.

## Phases and milestones

| Phase | Milestone | Done when |
|---|---|---|
| Foundation | M0 Test bench | planted faults are noticed |
| Foundation | M1 Native file | the log passes its checks and SQLite is removed |
| Native processing | M2 Indexes | every search equals a plain pass over all records |
| Native processing | M3 Selection | answers are equal, and a question about one thing costs the same in a larger collection |
| Native processing | M4 Changes | only affected answers are computed again |
| Use | M5 Agents | two harnesses, one after the other, answer the same requests |
| Use | M6 Stagville | the page is entered, questioned and reviewed |
| Growth | M7 One pass | open choices that do not affect each other no longer multiply the work |
| Growth | M8 Size | measured decision about the next step |

The first native prototype consists of M0 to M6. M0 to M3 are finished. [Engine architecture](engine-architecture.md#checks) defines the checks for M4 and M7.

### M0 to M3, finished

| Milestone | Result | Left open |
|---|---|---|
| M0 Test bench | Random collections with all kinds of claims, a second evaluation to compare with, planted faults, measurements that count steps | [Testing](testing.md) names what the second evaluation does not know |
| M1 Native file | A [log](engine-architecture.md#log) of our own with recovery, `verify` and `export` | none |
| M2 Indexes | [Searches](engine-architecture.md#indexes) for claims, rules, dates and uses | none |
| M3 Selection | A question is evaluated on [what can affect it](engine-architecture.md#selection) | Whether little is selected in a real collection is seen in M6 |

### M4 Changes

Entry condition. M3.

- Keep answers with the places that were searched for them.
- List the answers that a withdrawal or replacement affects.

Exit condition. After every step of random changes, kept answers equal new ones, and counters show that unaffected answers were not computed again.

### M5 Agents

Entry condition. M1. The owner has agreed to the [agent interface](agent-interface-specification.md) and to its open decisions.

- Divide `script` into the notation of records and the checking of cases, because `store` and `script` need each other at present.
- Build AI-01 to AI-05 and AI-07.
- Write the guide (AI-06) and try it in Pi, Codex and Claude Code.
- Write the list of requests and measure the translation.

Exit condition. The column "Met when" of the [requirements](agent-interface-specification.md#requirements) is fulfilled, and US-06 and US-08 of the [specification](specification.md#epics-and-user-stories) can be shown with invented records.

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

- Work on what is still slow within a single question. On present knowledge these are long chains.
- Decide whether indexes have to be kept on disk or a running program has to hold the database.

Exit condition. The measurement and the decision are in the journal.

## Status tracker

| Milestone | Status | Notes |
|---|---|---|
| M0 to M3 | completed | 2026-12-27, evidence in the [journal](journal.md) |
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
| The points under [open decisions](agent-interface-specification.md#open-decisions) of the agent interface | M5 | Given there |
| Which questions count as typical when the selection is judged | M6 | Questions a historian puts to the Stagville page |
| Which grounds are named if several are correct? | M7 | All minimal ones, up to the limit |

## Agreements and order

The owner agreed to M0 and M1 and then to M2 and M3 on 2026-12-27. The decisions taken with them are [ADR-02 to ADR-05](specification.md#decisions).

M4 to M6 are technically independent. Follow the [research sequence](#research-sequence) and the entry conditions above. A milestone is never reported as finished while one of its checks fails or was left out.
