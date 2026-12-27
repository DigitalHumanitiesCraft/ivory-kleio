---
title: Architecture
project:
  name: Ivory KLEIO
  repository: https://github.com/DigitalHumanitiesCraft/ivory-kleio
method:
  name: Promptotyping
  url: https://lisa.gerda-henkel-stiftung.de/digitale_geschichte_pollin
template:
  name: Vorlage Architecture
  version: "0.4"
  url: https://dhcraft.org/Promptotyping/promptotyping-document/architecture
status: draft
language: en
created: 2026-09-05
updated: 2026-12-27
related: [specification, temporal-specification, research-methodology, testing]
---

# Architecture

The Rust library contains a prototype of the general historical kernel with durable storage and a query notation, and the earlier temporal experiment. Storage for large collections and the agent harness remain proposed components. The documentation website is implemented with Astro and Starlight.

## Components

| Component | Responsibility | State |
|---|---|---|
| Temporal reference model | Synthetic year interpretations, validated possibility queries and JSON snapshots | Implemented |
| General historical kernel | Claims with grounds, disputable rules, alternatives, contradictions and reasons | Prototype |
| Persistence | SQLite file with revisions and records that are only ever added | Prototype |
| Query notation | Records and questions as text | Prototype |
| Indexes | Efficient access to large collections | Proposed |
| Agent harness | Context selection, typed tool calls, workflow state and recorded feedback | Proposed |
| LLM | Candidate interpretations, query plans and explanations | Proposed integration |
| Research interface | Source inspection, alternatives and scholarly decisions | Proposed |
| Documentation website | Specification, research records and explanatory examples | Implemented source |

The kernel remains callable independently of an LLM. These responsibilities do not imply separate packages.

## Historical data flow

A research request becomes an inspectable proposed operation. The harness supplies evidence, interpretation and explicit context. The kernel validates formal preconditions and evaluates the operation. A result retains input references and applicable rules. The researcher records how an interpretation is used.

Invalid input, unsupported or undefined operations, absent evidence and valid results require distinct outcomes. A generated proposal, formal validation and scholarly adoption remain separate records.

The relationships between token, interpretation, assertion and entity remain research questions. A versioned assertion graph is a candidate structure. A graph does not by itself define uncertainty semantics.

## Kernel prototype

[Core model](core-model.md) owns the meaning of records and answers, [Notation](notation.md) their written form.

| Module | Responsibility |
|---|---|
| `record` | What is stored |
| `state` | Content at one revision and the conditions a record must meet |
| `store` | Commits, revisions and the file |
| `view` | Which interpretations and alternatives count for whom |
| `evaluate` | What follows from interpretations taken to hold, with reasons and contradictions |
| `answer` | What matters for a question, the combinations of alternatives, and their summary |
| `extent`, `calendar`, `value` | Sets of possible numbers, day numbers and values |
| `text`, `script` | The notation, and files with records, questions and expected answers |

Evaluation derives facts by applying every rule until nothing changes. Rules that count, or that conclude from what a complete record lacks, wait until everything they look at has been derived, and a rule that would count its own result is refused. Each fact keeps the smallest sets of interpretations that lead to it, as in systems that maintain assumptions.

A question is evaluated twice. A first pass replaces every number and date by an unknown one and takes all alternatives together. It decides which interpretations and alternatives can matter, and is meant to err only by including too many. The exact pass then runs once for each combination of the alternatives that matter. The number of combinations is limited, and a question that exceeds the limit is refused.

A database is one SQLite file. [Its schema](../src/schema.sql) has a table of revisions and a table of records, each record in JSON. Conclusions are never stored. A commit is one transaction, so after a crash it is there completely or not at all. Triggers refuse to change or delete what is stored, which keeps other programs from doing so by accident. On opening, the program reads all records and checks them again, because other programs can write to the file. Damage is reported without repair. SQLite keeps no checksums, so a changed letter inside a wording is not noticed. The program locks the file while it has it open.

SQLite was chosen on 2026-12-27 in place of a text file of our own. It needs no server, it takes over atomic writing, recovery and locking, and other programs can read the records with SQL. The [comparison with SQL](../research-artefacts/sql-comparison/README.md) gives the reason for keeping the evaluation separate. The database holds everything in memory after opening. Finding records through indexes becomes useful with collections that exceed memory, and needs an evaluation that knows in advance which records a question can touch.

The SQLite source is compiled along with the program, which needs a C compiler. With `--no-default-features` the program uses an SQLite library that is already installed. Version 3.45.3 or later is required, built to initialise itself, which the library shipped with Python for Windows is not.

Numbers are exact fractions from `num-rational`, because sums of pence and dollars are not exact in floating point.

## Temporal reference model


The [temporal contract](temporal-specification.md) is implemented as one Rust library and a command-line binary. Tagged temporal values retain their declared form. A pinned toolchain and dependency lockfile define the build inputs. Tempfile is a development dependency for isolated process tests.

`src/temporal.rs` owns raw input types, semantic validation, snapshot encoding and `could_occur_in_year`. The temporal specification owns their meanings and supported validation boundaries. `src/bin/ivory-temporal.rs` handles arguments, file I/O and the JSON report, including reopening and comparing the saved data. Keeping this as a Cargo binary lets integration tests invoke the built program directly without recursively invoking Cargo.

Tests use independent expected data, bitmasks or materialized sets and actual child processes. Test oracles and filesystem concerns remain outside the semantic library. [Testing](testing.md) defines the procedures and [the mutation configuration](../.cargo/mutants.toml) scopes the separately installed audit tool.

Snapshot round trips test bounded semantic preservation. Transactions, recovery, indexing and general query execution require later engine mechanisms.

Existing storage components can carry the semantic kernel if they satisfy its requirements. Optimised queries must agree with a simple reference evaluation. Uncertain conditions may require a dedicated evaluator with rules distinct from ordinary host-language Boolean branching.

Distributed conflict resolution concerns synchronisation. It does not determine the scholarly meaning of contradictory sources.

## Agent integration

The [agent case](../research-artefacts/cases/agent-interpretation.md) defines a later evaluation target. Calls retain invocation identity, input references, available configuration and actual output. Repeated model calls can produce different proposals.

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
| `cases/` | Records, questions and expected answers in the notation |
| `src/bin/ivory-temporal.rs` | File-based save, reopen and query program |
| `tests/` | Contract, finite-model, fixed-reference and actual process checks |
| `tests/fixtures/` | Frozen inputs and independently authored expected results |
| `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml` | Package, resolved dependencies and compiler version |
| `.github/workflows/rust.yml` | Linux and Windows checks for the temporal experiment |
| `.cargo/mutants.toml`, `.github/workflows/mutations.yml` | Bounded mutation audit configuration and manual workflow |
| `site/src/` | Authored pages, components and styles |
| `site/scripts/` | Source synchronisation, content checks and built-link validation |
| `site/dist/` | Ignored static output |
| `.github/workflows/pages.yml` | Verification and manual publication workflow |

A future WebAssembly adapter will reuse the same core operation in the browser.

## Build and deployment

[Testing](testing.md) owns commands and verification boundaries. [GitHub Pages](https://docs.github.com/en/pages/getting-started-with-github-pages/what-is-github-pages) hosts the static output under `/ivory-kleio/`. A [GitHub Actions workflow](https://docs.github.com/en/pages/getting-started-with-github-pages/using-custom-workflows-with-github-pages) checks pushes and pull requests. Deployment requires a manual run and configured Pages settings.

A backend harness would run locally or in a separately hosted service. The documentation site supplies no such backend.
