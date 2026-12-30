---
title: Architecture
project:
  name: Ivory KLEIO
  repository: https://github.com/DigitalHumanitiesCraft/ivory-kleio
method:
  name: Promptotyping
  url: https://lisa.gerda-henkel-stiftung.de/digitale_geschichte_pollin
template:
  name: Architecture template
  version: "0.4"
  url: https://dhcraft.org/Promptotyping/templates/architecture.md
status: draft
language: en
created: 2026-09-05
updated: 2026-12-30
related: [engine-architecture, agent-interface-specification, specification, temporal-specification, research-methodology, testing]
---

# Architecture

This document describes the code as it is. The Rust library contains a prototype of the general historical kernel with a query notation, a file format and indexes of its own, and the earlier temporal experiment. [Engine architecture](engine-architecture.md) gives the reasons for the design and describes what is to follow. The documentation website is implemented with Astro and Starlight.

## Components

| Component | Responsibility | State |
|---|---|---|
| Temporal reference model | Synthetic year interpretations, validated possibility queries and JSON snapshots | Implemented |
| General historical kernel | Claims with grounds, disputable rules, alternatives, contradictions and reasons | Prototype |
| Persistence | A log of our own to which commits are only ever added | Prototype |
| Query notation | Records and questions as text | Prototype |
| Indexes and selection | Finding records and collecting what can affect a question | Prototype |
| Changes | Updating named questions after a commit | [Prototype](engine-architecture.md#changes) |
| One pass | Evaluating all readings at once | [Proposal](engine-architecture.md#all-readings-in-one-pass) |
| Evidence and revision | Inspect a saved answer, repeat a question or compare revisions | [Native commands](notation.md#inspect-and-revise-a-result) |
| Agent interface | Guide, protected mode and evaluation with existing harnesses | Proposed in [Agent interface](agent-interface-specification.md) |
| Agent harness of the project | Context selection, workflow state and recorded feedback beyond what existing harnesses offer | Idea, decided after experience with the interface |
| LLM | Candidate interpretations, query plans and explanations | Proposed integration |
| Research interface | Source inspection, alternatives and scholarly decisions | Proposed |
| Documentation website | Specification, research records and explanatory examples | Implemented source |

The kernel remains callable independently of an LLM. These responsibilities do not imply separate packages.

## Intended data flow

A research request is to become an inspectable question or proposal. The harness supplies evidence, interpretation and explicit context. The kernel validates formal preconditions and evaluates. A result retains input references and applicable rules. The researcher records how an interpretation is used. The part of the kernel exists, the part of the harness is proposed.

Invalid input, unsupported or undefined operations, absent evidence and valid results require distinct outcomes. A generated proposal, formal validation and scholarly adoption remain separate records.

## Kernel prototype

[Core model](core-model.md) owns the meaning of records and answers, [Notation](notation.md) their written form.

| Module | Responsibility |
|---|---|
| `record` | What is stored |
| `state` | Content at one revision and the conditions a record must meet |
| `index` | Finds records by name, property, value and use |
| `store` | Commits, revisions and the state that follows from them |
| `log` | The file, its lock and what is left of it after a crash. It knows nothing about records. |
| `codec` | The form of a record in the file |
| `view` | Which interpretations and alternatives count for whom |
| `evaluate` | What follows from interpretations taken to hold, with reasons and contradictions |
| `select` | Collects what can affect a question with the help of the indexes |
| `session` | Owns an open store and keeps the inputs and results of named questions in memory. It checks dependencies after a confirmed commit and renders evidence at the current revision. |
| `answer` | What matters for a question, the combinations of alternatives, and their summary |
| `evidence` | Resolve grounds and [derivation witnesses](notation.md#follow-a-derivation) to their records, preserve the request and compare a saved report with a fresh evaluation |
| `revision` | Check an append against the open revision and compare two answers in the same perspective |
| `extent`, `calendar`, `value` | Sets of possible numbers, day numbers and values |
| `text`, `script` | The notation, and files with records, questions and expected answers |

Evaluation derives facts by applying every rule until nothing changes. Rules that count, or that conclude from what a complete record lacks, wait until everything they look at has been derived, and a rule that would count its own result is refused. Each fact keeps the smallest sets of interpretations that lead to it, as in the assumption-based system of de Kleer (1986), described in the [reading note](../research-artefacts/reading-notes/database-techniques.md).

A question is evaluated on the interpretations that `select` has collected for it, and in two passes. The first one replaces every number and date by an unknown one, keeps the units that are recorded, and takes all alternatives together. It decides which interpretations and alternatives can matter, and is meant to err only by including too many. The exact pass then runs once for each combination of the alternatives that matter. The number of combinations is limited, and a question that exceeds the limit is refused.

The exact pass pairs each set of grounds with one witness. Conjunction combines the contributing claim positions, reported statements and distinct calculations. Disjunction retains one witness for each surviving set of grounds. A count or sum keeps the witness of the selected contribution for each item. During recursion the first witness for unchanged grounds survives. A change of witness alone does not extend the fixed point. Reproduction of version 2 reports restores the earlier preference for the latest derivation. Grouping by value preserves the witnesses under their respective combinations. They are computed in memory and leave the database file format unchanged.

A database is one file. [Engine architecture](engine-architecture.md#log) describes its layout, the order of writing and what is accepted on opening. Conclusions are never stored. On opening, the program reads all records, checks them again and builds the indexes, and afterwards it holds everything in memory. A commit changes this state in place. If it is refused, the state is built again from the commits before it. Damage is reported without repair. The program locks the file while it has it open, so that two programs cannot read it at the same time either.

The place where the log writes is a trait with four operations, namely length, read, write and synchronise. The program uses a file, and the tests use a simulated disk that forgets what was not synchronised.

Before a commit is stored, it is written in the notation, read again and compared. What does not come back unchanged is refused, so that `export` never fails on something stored.

Numbers are exact fractions from `num-rational`, because sums of pence and dollars are not exact in floating point.

## Temporal reference model

The [temporal contract](temporal-specification.md) is implemented as one Rust library and a command-line binary. Tagged temporal values retain their declared form. A pinned toolchain and dependency lockfile define the build inputs. Tempfile is a development dependency for isolated process tests.

`src/temporal.rs` owns raw input types, semantic validation, snapshot encoding and `could_occur_in_year`. The temporal specification owns their meanings and supported validation boundaries. `src/bin/ivory-temporal.rs` handles arguments, file I/O and the JSON report, including reopening and comparing the saved data. Keeping this as a Cargo binary lets integration tests invoke the built program directly without recursively invoking Cargo.

Tests use independent expected data, bitmasks or materialized sets and actual child processes. Test oracles and filesystem concerns remain outside the semantic library. [Testing](testing.md) defines the procedures and [the mutation configuration](../.cargo/mutants.toml) scopes the separately installed audit tool.

Snapshot round trips test bounded semantic preservation.

## Agent integration

The [agent case](../research-artefacts/cases/agent-interpretation.md) defines a later evaluation target. Calls are to retain invocation identity, input references, available configuration and actual output. Repeated model calls can produce different proposals. [Agent interface](agent-interface-specification.md) describes how agents are to use the database.

Source documents are research input and do not gain authority to change tool permissions. The harness invokes declared kernel operations. Credentials remain outside tracked files and public browser bundles.

## Website implementation

The site uses [Astro](https://docs.astro.build/en/guides/deploy/github/) and [Starlight](https://starlight.astro.build/) with npm and Node.js 24. Exact dependencies are declared in [package.json](../site/package.json) and the committed lockfile.

The source preparation script reads canonical repository documents and the corpus CSV. It emits ignored Markdown under `site/src/content/docs/generated/`, with source attribution and mapped cross-references. Authored explanations remain in `site/src/content/docs/`.

Shared Astro components and a custom stylesheet implement the specification layout. Pagefind supplies static search. Font packages are bundled locally. There are no model API calls in the website.

## Repository structure

| Location | Contents |
|---|---|
| `knowledge/` | Maintained project knowledge |
| `research-artefacts/` | Corpus, proposal, reading notes and acceptance cases |
| `src/` | Rust kernel prototype and temporal reference model |
| `src/bin/ivory.rs` | Command line of the prototype |
| `src/bin/ivory/explain.rs` | Follow the [evidence of a saved finding](notation.md#explain-a-saved-finding) after strict reproduction |
| `examples/measure.rs` | Large invented collections, how long they take and how much of them is selected |
| `scripts/csv_to_ivory.py` | Prepare one delivery for the native loader using Python's standard library |
| `scripts/check_csv_reader.py`, `scripts/check_regesta.py` | Check the converter on synthetic boundary cases and both complete local exports. Optionally keep the [year study](notation.md#inspect-year-searches) as a native database. |
| `scripts/planted_faults.py` | Puts faults into copies of the code and checks that a test notices them |
| `cases/` | Records, questions and expected answers in the notation |
| `src/bin/ivory-temporal.rs` | File-based save, reopen and query program |
| `tests/` | Checks of the prototype and of the temporal model, listed in [Testing](testing.md) |
| `tests/fixtures/` | Frozen inputs and independently authored expected results |
| `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml` | Package, resolved dependencies and compiler version |
| `.github/workflows/rust.yml` | Checks on Linux and Windows, and the planted faults |
| `.cargo/mutants.toml`, `.github/workflows/mutations.yml` | Bounded mutation audit configuration and manual workflow |
| `site/src/` | Authored pages, components and styles |
| `site/scripts/` | Source synchronisation, content checks and built-link validation |
| `site/dist/` | Ignored static output |
| `.github/workflows/pages.yml` | Verification and manual publication workflow |

A future WebAssembly adapter will reuse the same core operation in the browser.

## Build and deployment

[Testing](testing.md) owns commands and verification boundaries. [GitHub Pages](https://docs.github.com/en/pages/getting-started-with-github-pages/what-is-github-pages) hosts the static output under `/ivory-kleio/`. A [GitHub Actions workflow](https://docs.github.com/en/pages/getting-started-with-github-pages/using-custom-workflows-with-github-pages) checks pushes and pull requests. Deployment requires a manual run and configured Pages settings.

A backend harness would run locally or in a separately hosted service. The documentation site supplies no such backend.
