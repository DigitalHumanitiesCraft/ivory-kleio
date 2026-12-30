# Ivory KLEIO – A Native Database Management System for Historical Information

*Knowledge-Led Exploration, Interpretation and Operationalisation of Historical Information*

The [project](knowledge/project.md) develops an embedded database in Rust. Researchers can ask which conclusions survive a change of interpretation. The kernel executes its own [notation](knowledge/notation.md) directly. Neither SQL nor SPARQL is required.

Ivory KLEIO investigates how source evidence, historical context and uncertainty can remain explicit through computation and revision. Its name connects the [Ivory programme](https://ivorytower.hypotheses.org/88) with source-oriented processing in [Kleio](https://www.uni-trier.de/fileadmin/fb3/GES/Grotum/kleio/HGR-A23.pdf).

## Current status

This repository contains a Rust prototype of the database kernel, the research foundation and the source of its documentation website. The prototype stores what is transmitted, what is claimed about it, who claims it on which grounds, and the rules by which people draw conclusions. It answers a question separately for every combination of open readings that can hold together. [Difficult cases](research-artefacts/cases/catalogue/README.md) on texts, places, events, quantities and theory test it. They are invented. A further case holds one page of a real store book. A [comparison](research-artefacts/sql-comparison/README.md) with ten of the cases in SQLite shows that SQL can answer them once a general evaluation has been added. Records are kept in a file format of our own, which is tested against simulated crashes. The [native engine](knowledge/engine-architecture.md) finds claims through its own indexes and evaluates a question on what can affect it. Keeping answers up to date after a change and the [interface for agents](knowledge/agent-interface-specification.md) are not implemented yet. Website publication is pending the substantive, visual and keyboard review recorded in the [plan](knowledge/plan.md).

Start with the [scientific one-pager](research-artefacts/ivory-kleio-proposal.md) for the argument, the [knowledge index](knowledge/INDEX.md) for maintained documentation, or the [work plan](knowledge/plan.md) for next work.

## The research problem

A date may admit competing readings. A monetary amount depends on historical units and context. A conclusion can depend on an assumption that later changes. These conditions affect what a computation means.

Consider this synthetic example.

| Recorded interpretation of one event | Could it have occurred in 1705? |
|---|---|
| Either 1700 or 1710, with the alternatives exhaustive | No |
| Any year in the inclusive interval from 1700 to 1710 | Yes |

The query asks about possibility under the recorded interpretation. Converting alternatives into an interval changes the answer. Replacing either with a midpoint discards its uncertainty. The [case](research-artefacts/cases/temporal-alternatives.md) states the assumptions and expected results.

The research therefore concerns data structures and the semantics of operations, queries and persistent storage.

## Research objectives

1. Reconstruct historical information requirements through systematic primary reading of the relevant Ivory and Kleio corpus.
2. Formalise values and contexts, including forms of uncertainty and dependencies between interpretations.
3. Define operations whose results preserve their assumptions and source connections.
4. Develop a native database engine whose storage, indexes, changes and queries work on claims, readings and contradictions.
5. Investigate an agentic environment for inspecting proposals and revising scholarly decisions.
6. Compare the approach with alternative implementations using equivalent information and rules.

The [dissertation](https://unipub.uni-graz.at/obvugrhs/12127700) supplies the conceptual foundation, the Bookkeeping Ontology and documented source-driven workflows. The [requirements integration](knowledge/requirements-integration.md) connects every R and H identifier to dissertation passages, existing examples and specific open questions. Existing examples are examined before adding source material. The [source inventory](research-artefacts/corpus.csv) records the differing reading states.

## Database and research environment

The Rust kernel stores claims in a file format of its own, finds them through its own indexes and answers questions about them. Researchers are to ask in natural language through a harness of their choice, such as Pi, Codex or Claude Code. The LLM translates the request, and the database computes the answer.

The model can propose interpretations, query plans and explanations. The kernel evaluates declared operations under explicit assumptions. The research interface makes the sources and decisions inspectable. A model proposal, formal validation and scholarly adoption remain distinguishable.

Model confidence does not directly quantify historical certainty. Retained model outputs document what occurred, while a new invocation may produce a different proposal. The kernel remains callable independently of an LLM.

The [architecture](knowledge/architecture.md) describes these boundaries. The [plan](knowledge/plan.md) names the next steps of the database. Whether the information model serves historians has not been reviewed, and how the harness works remains open.

## Prototype and website

[Core model](knowledge/core-model.md) describes the prototype and [Notation](knowledge/notation.md) how records and questions are written. From a checkout with rustup installed, store the case of a disputed fire and ask when the town burned:

```sh
cargo run --locked --bin ivory -- load cases/quantities-3-fire.ivory target/fire.ivory-db
cargo run --locked --bin ivory -- ask target/fire.ivory-db "find ?day where fire date ?day" --at 2
cargo run --locked --bin ivory -- check cases/quantities-3-fire.ivory
```

`load` refuses a file that exists, so a second run needs another name.

The answer names the readings under which each date follows and the interpretations it rests on. `check` asks the questions written in the file and compares the answers with the expected ones.

An [earlier experiment](knowledge/temporal-specification.md) is a Rust reference model for the temporal example. It retains source wording and interpretation, answers one year-membership query with a structured explanation, and preserves the result through JSON save and reload.

It runs with:

```sh
cargo run --locked --bin ivory-temporal -- research-artefacts/cases/temporal-alternatives.json 1705 target/temporal-roundtrip.json
```

The repository selects Rust 1.98.1. The program loads the synthetic records, queries 1705, saves them to a new file and repeats the query after reopening it. Its JSON report contains `round_trip_verified: true`, with `possible: false` for record A and `possible: true` for record B. Each result includes the source, temporal interpretation and applied rule. The output path must not exist yet, so a repeated run needs a new filename.

Run `cargo test --locked --all-targets` for all tests of the prototype and of the earlier experiment. They create their own temporary directories. [Testing](knowledge/testing.md) owns the deterministic strategy, offline commands and bounded mutation audit. [The knowledge index](knowledge/INDEX.md#core-knowledge) identifies the core documents and their distinct responsibilities.

The website presents the project as a research specification, with precise statements of scope, implementation status, requirements and sources. [Website specification](knowledge/website-specification.md) defines its contents, and [Design](knowledge/design.md) records the neutral document format. A later executable browser demonstration should reuse the Rust operation through WebAssembly.

## Repository structure

| Location | Purpose |
|---|---|
| [knowledge/](knowledge/INDEX.md) | Maintained purpose, requirements, architecture, website brief, design, method and work continuity |
| [research-artefacts/](research-artefacts/) | Scientific proposal, source inventory, reading notes and acceptance cases |
| [src/](src/) | Rust kernel and the earlier temporal model |
| [cases/](cases/) | Records, questions and expected answers for the prototype |
| [src/bin/ivory.rs](src/bin/ivory.rs) | Command line access to a database file |
| [src/bin/ivory-temporal.rs](src/bin/ivory-temporal.rs) | Executable save, reopen and query program |
| [tests/](tests/) | Tests of the prototype and of the earlier experiment |
| [source-material/](source-material/README.md) | Acquisition and reuse conventions for research inputs |
| [site/](site/) | Astro website, generated-source integration and verification scripts |
| [AGENTS.md](AGENTS.md) | Shared working instructions for coding agents |

Website setup and commands are documented in [Build this website](site/src/content/docs/contributing/website.md).

The project follows [Promptotyping](https://lisa.gerda-henkel-stiftung.de/digitale_geschichte_pollin). Small experiments can accompany primary reading. Adoption of the domain baseline requires documented evidence, defined behavior and review.

## Contributing and licensing

Contributions can develop source analysis, formalise an operation, supply a counterexample or implement specified behavior. Read [CONTRIBUTING.md](CONTRIBUTING.md) and the [testing strategy](knowledge/testing.md).

Original text uses [CC BY 4.0](LICENSE). Code uses [MIT](LICENSE-CODE). Third-party materials retain their own terms.
