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

1. Review the [core model](core-model.md#what-can-be-disputed-independently) together. Apply the [source criterion](specification.md#adr-06-source-derivation-defines-historical-information), [provenance and new content](specification.md#adr-07-occurrences-and-new-content) and [reference as an interpretation](specification.md#adr-08-occurrence-content-and-reference). Use the [corpus check](journal.md#2026-12-30-reference-revision-check) to examine which conclusions retain independent grounds after a [correction](interpretation-result.md#correction-without-retrospective-adoption).
2. Complete [Stagville](../research-artefacts/cases/stagville-currency.md) in M6. Check the image, the proposed readings and all five questions, including the two independent changes in Q5. Distinguish two records of one transaction from two transactions of equal value.
3. Give agents access in M5. Check natural language translation separately from execution and scholarly adoption.
4. Review the [M4 checks](journal.md#2026-12-30-questions-across-revisions). When a reading changes, check both the value and its grounds. An independent derivation may preserve the value.
5. Compare equivalent questions and evidence in separate experiments. Measure modelling effort, silent errors, traceability, revision behaviour and execution cost. No comparison system is a runtime dependency.
6. Test M7 and M8 on larger collections. Check which distinctions generalise to disputed identities, dates in correspondence and competing event reconstructions. Record where a domain rule suffices and where the kernel needs to change.

### Material for model review

Use the full historical corpus for each comparison. State which records the question applies to and account for exclusions, ambiguity and missing evidence across the whole corpus. Individual examples illustrate the result. For the present review the working corpus is the [complete local delivery of Regesta Imperii IV,2 and its register](journal.md#2026-12-30-regesta-and-register). Stagville retains its specific purpose in M6. The synthetic catalogue tests the behaviour of the program.

## Target state

The owner commissioned implementation, tests and evaluation on 2026-12-30. The product goal is an independent native database in which historians can describe a complete collection, reconstruct relationships under competing interpretations, test hypotheses and revise their consequences. The model, storage, processing and questions must preserve the evidence needed to retrace each result to sources, readings, assumptions, operations and responsible agents.

Assess this goal through the [complete delivery](testing.md#complete-delivery), the [kernel tests](testing.md#prototype-acceptance) and a separate scholarly assessment. A repeatable computation can still answer the wrong historical question. For each research task, reviewers should identify the intended source units, specify which conclusions and grounds may change, inspect the reported evidence and explain any divergence. Record missing evidence and silent errors separately from explicit refusals. [Agent evaluation](agent-interface-specification.md#evaluation) measures translation independently.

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
| Native processing | M3 Selection | the [selection checks](testing.md#prototype-acceptance) find equal answers in the tested collections, and the measured work for one item stays the same in the larger test register |
| Native processing | M4 Changes | only affected answers are computed again |
| Use | M5 Agents | two harnesses, one after the other, answer the same requests |
| Use | M6 Stagville | the page is entered, questioned and reviewed |
| Growth | M7 One pass | open choices that do not affect each other no longer multiply the work |
| Growth | M8 Size | measured decision about the next step |

The first native prototype consists of M0 to M6. M0 to M3 passed their recorded checks. A [later boundary test](journal.md#2026-12-30-disputes-beyond-the-displayed-grounds) found and corrected a discrepancy outside the original M3 comparisons. [Engine architecture](engine-architecture.md#checks) defines the checks for M4 and M7.

### M0 to M3, finished

| Milestone | Result | Left open |
|---|---|---|
| M0 Test bench | Random collections with all kinds of claims, a second evaluation to compare with, planted faults, measurements that count steps | [Testing](testing.md) names what the second evaluation does not know |
| M1 Native file | A [log](engine-architecture.md#log) of our own with recovery, `verify` and `export` | none |
| M2 Indexes | [Searches](engine-architecture.md#indexes) for claims, rules, dates and uses | none |
| M3 Selection | The [original comparisons](journal.md#2026-12-27-indexes-and-selection) now have separate [boundary tests](../tests/disputes.rs) for omitted grounds and record order. | The [evidence](engine-architecture.md#what-is-known-and-what-may-differ) covers the tested collections. M6 examines how much a real question selects. |

### M4 Changes

Entry condition. M3.

The [session](notation.md#keep-questions-open) keeps answers with the places searched for them. It lists the registered questions affected by a withdrawal or replacement. A [comparison](engine-architecture.md#changes) can identify a changed answer even when its value is unchanged. Check shortened lists of grounds separately.

Exit condition. After every step of random changes, kept answers equal new ones, and counters show that unaffected answers were not computed again.

The [revision and scope checks](journal.md#2026-12-30-counts-and-conflict-proofs-after-revision) distinguish the loss of a visible proof from an unknown change behind the display limit. The comparison covers registered questions. The delivery experiment measures reuse for a specific edit. Other changes can trigger conservative recomputation. The [search path](journal.md#2026-12-30-why-a-dispute-enters-a-question) explains which interpretations connect a dispute to a question. The exact proof can cite a different reading. The [application record](notation.md#inspect-a-rule-application) also distinguishes two derivations with the same claims and answer when the rule or question binds a different entry.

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

Exit condition. Record the entries and their state of checking. Check all five questions against the contract, including the refusal in Q2 and both changes in Q5. The owner or a historian must review the readings. For M6, repeat the questions at each revision to compare the results. Automatically identifying affected answers belongs to [M4](#m4-changes).

#### Proposed review of the Stagville page

This prepares M6. The [case contract](../research-artefacts/cases/stagville-currency.md) sets out the expected answers. No reading has received human approval. Check page 75 of the ledger against [image 7956](https://fromthepage.com/display/display_page?page_id=7956). The entries below name hypotheses to examine.

| Question | Model distinction and expected result | Human check |
|---|---|---|
| Q1, cost of S1–S4 | Two derivations can yield nearly equal values. Retain the distinct grounds even if rounding hides a difference. | Read the signs, columns and written total. Assess the rates R1 and R2, the repetition hypothesis R3 and the regional currency attribution separately. |
| Q2, all amounts | Refuse the raw sum under the proposed readings for incompatible units and double counting. Conversion resolves only the unit problem. | Check whether each aligned pair concerns one purchase and whether the four lines concern distinct purchases. |
| Q3, balance S6 | The computed equivalent adds a conditional valuation. A query for an amount recorded in the column finds none. | Inspect the image for an empty column, check the mark read as V.C. and assess whether the rates apply to a balance. |
| Q4, tobacco S5 | The contract treats R4a and R4b as exclusive. Test a refinement that preserves the written figure alongside an emendation and makes only the two intended amounts exclusive. Keep the description separately. | Inspect the shilling digit. Does the written 4 express the intended amount, or do weight, price and conversion warrant an emendation? |
| Q5, revision | Withdrawing R3 leaves the column route intact. Changing R1 alone holds R3 fixed, affects S6 and the tobacco description and conflicts numerically with the dollar entry in S1. Keep prior grounds and decisions. | Judge whether to show the subtotal or refuse it. Check S1 and reassess the grounds for R3 under the changed rate. |

Confirm that the questions match historical practice. The [case review](../research-artefacts/cases/stagville-currency.md#executable-case) lists what each query checks and what remains open.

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
| M0 to M3 | completed | 2026-12-27, [recorded checks](journal.md#2026-12-27-indexes-and-selection) and [M3 evidence limit](engine-architecture.md#what-is-known-and-what-may-differ) |
| M4 | implemented and tested | [Random edits, case catalogue and complete delivery](journal.md#2026-12-30-questions-across-revisions). [Recording order](journal.md#2026-12-30-recording-order-in-the-native-history) survives reopening. Selectivity is measured for the specified changes. |
| M5 | pending | [Interface choices](agent-interface-specification.md#open-decisions) remain open |
| M6 | partially tested | [Q2 refusals](journal.md#2026-12-30-sums-by-reference) and [separate revisions](journal.md#2026-12-30-stagville-revisions) have executable checks. The [readings and questions](#proposed-review-of-the-stagville-page) await human review. |
| M7 and M8 | pending | Proposed on 2026-12-27 |

The [native delivery run](journal.md#2026-12-30-native-revision-and-evidence) tested revision by reevaluating a given question. M4 adds selective reuse within a session. [Saved questions](notation.md#resume-questions-after-closing-the-database) extend this check across sessions. The CLI reports cover parts of M5. The harness comparison and human review in M6 remain outstanding.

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
