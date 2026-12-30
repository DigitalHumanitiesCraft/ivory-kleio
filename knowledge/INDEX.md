---
title: Index
project:
  name: Ivory KLEIO
  repository: https://github.com/DigitalHumanitiesCraft/ivory-kleio
method:
  name: Promptotyping
  url: https://lisa.gerda-henkel-stiftung.de/digitale_geschichte_pollin
template:
  name: Index template
  version: "0.6"
  url: https://dhcraft.org/Promptotyping/templates/index.md
status: draft
language: en
created: 2026-09-05
updated: 2026-12-30
version: "0.1"
related: [project, research-methodology, requirements-integration, interpretation-result, specification, core-model, notation, engine-architecture, agent-interface-specification, temporal-specification, architecture, testing, website-specification, design, plan, journal, journal-archive]
---

# Index

Ivory KLEIO is a native database management system for historical information. Start with the [source criterion](specification.md#adr-06-source-derivation-defines-historical-information), [provenance and new content](specification.md#adr-07-occurrences-and-new-content) and [occurrence, content and reference](specification.md#adr-08-occurrence-content-and-reference). Compare the [proposed representation](interpretation-result.md#a-finite-representation) with what the [prototype represents](core-model.md#present-prototype).

## Core knowledge

| Document | Function and routing question | Update trigger |
|---|---|---|
| [Project](project.md) | What are the scientific purpose and product boundaries? | Scope or contribution changes |
| [Research methodology](research-methodology.md) | How are sources read and concepts formalized? | A research procedure or source criterion changes |
| [Requirements integration](requirements-integration.md) | How do dissertation findings, R representation needs, H operations and existing examples connect? | A mapped requirement, source passage, example or evidence boundary changes |
| [Specification](specification.md) | What behavior is required, for which scholarly work and on what grounds? | A requirement, user story, product boundary or decision changes |
| [Core model](core-model.md) | How does the prototype represent historical information, and what do its answers mean? | A record, a rule of the kernel, the evaluation or a known limit changes |
| [Interpretation result](interpretation-result.md) | How might we represent derivation, compare contents and reassess grounds? | The research variant changes or receives a scholarly decision |
| [Notation](notation.md) | How are records, questions and expected answers written? | An entry, claim, condition or form of answer changes |
| [Engine architecture](engine-architecture.md) | How does the native engine store, find and select claims, and how is it checked? | A design decision, a check or a condition for giving up changes |
| [Agent interface](agent-interface-specification.md) | How do researchers use the database through an agent harness, and what does the program need for it? | A requirement of the interface, the command line or a harness changes |
| [Temporal specification](temporal-specification.md) | What do the data, operation and versions of the earlier year experiment mean? | A temporal field, rule, error, equivalence or acceptance criterion changes |
| [Architecture](architecture.md) | How is the present code organized? | A component, dependency or technical choice changes |
| [Testing](testing.md) | How is each promised behavior checked and what does that establish? | A test procedure or evidence boundary changes |

The general specification retains provisional research requirements. The temporal specification owns the implemented experimental contract independently of their future adoption. Expected answers live in the case files, test procedures in testing, and observed runs in the journal. This separates their update triggers while keeping each fact at one maintained location.

## Website and continuity

| Document | Function and routing question | Update trigger |
|---|---|---|
| [Website specification](website-specification.md) | What should visitors learn and which pages can be published? | A learning path or publication criterion changes |
| [Design](design.md) | How should the website present research and interactions? | A visual or interaction choice gains evidence |
| [Plan](plan.md) | Which milestones lead to the native engine, and which of them are agreed? | A milestone is agreed, finished or changed |
| [Journal](journal.md) | What is open, including incoming deltas, and which substantive transitions occurred and why? | A change is integrated, corrected or rejected, or a point opens or closes |
| [Journal archive](journal-archive.md) | What is the full wording of entries that the journal has condensed? | The journal is condensed |

## Storage zones

`knowledge/` contains maintained project knowledge. `research-artefacts/` contains the [corpus inventory](../research-artefacts/corpus.csv), reading records and cases. The temporal and agent cases and the [case catalogue](../research-artefacts/cases/catalogue/README.md) are synthetic. The [comparison with SQL](../research-artefacts/sql-comparison/README.md) holds ten cases of the catalogue in SQLite. The [Stagville currency contract](../research-artefacts/cases/stagville-currency.md) is a draft on a historical source. [Source material](../source-material/README.md) records acquisition and reuse. Local downloads use the ignored `source-material/local/` location.

`site/` contains the website source. Its preparation script renders selected canonical documents and the corpus into ignored generated Markdown. [Build this website](../site/src/content/docs/contributing/website.md) describes maintenance.

`src/` contains the prototype, whose modules [Architecture](architecture.md#kernel-prototype) lists, and `src/bin/ivory.rs` makes it available on the command line. `cases/` holds its cases. `src/temporal.rs` and `src/bin/ivory-temporal.rs` contain the earlier year experiment. `examples/measure.rs` measures large invented collections, and `scripts/planted_faults.py` checks the tests. `tests/` checks both contracts, and `tests/fixtures/` retains fixed inputs and independently written expectations. Cargo writes build output under ignored `target/`, where mutation reports also live. [Testing](testing.md#reference-model-acceptance) owns the commands and evidence limits.

The root [AGENTS.md](../AGENTS.md) provides the shared action layer. [CLAUDE.md](../CLAUDE.md) routes to it for runtimes that load that filename.

## Reading paths

Start a session with this index, then the Open section at the beginning of the journal. For orientation, continue with project, requirements integration and specification. For source work, use research methodology and the corpus inventory. For the prototype, read core model, architecture and testing. For the native engine, read plan, engine architecture and core model. For the use through agents, read plan, agent interface, notation and core model. For the year experiment, read temporal specification; consult the general specification for its requirement rationale. For website work, use website specification and design. Consult the journal for observed evidence or the reason for a transition, and plan for open work.

## Where material is described

The corpus inventory, the source-acquisition record and the case files describe the material. The first historical collection with its own acquisition and structure receives a data document.

## Convention

The knowledge base follows the [convention for Promptotyping Documents](https://dhcraft.org/Promptotyping/templates/convention.md). English section titles adapt the referenced templates to this research project.

The common document schema version is owned by this index. Sibling documents inherit it. Their content dates and template versions remain independent. The temporal contract separately versions its snapshot format, synthetic domain and operation rule.

This repository owns the current project purpose, requirements, architecture and their evidence. The [scientific proposal](../research-artefacts/ivory-kleio-proposal.md) and README present that maintained knowledge for different reading tasks. The website renders canonical specifications and separately authored explanations. Executable tutorials follow working software. Private workspace notes route to this repository and retain broader theoretical connections. Public contributors need no private workspace access.

## Terms

- Agent harness: the runtime that selects context, mediates tools and maintains an agent's work state.
- Commit: records that are added together, completely or not at all. It creates a revision.
- Claim: a statement, a rule or another assertion of a stated kind within an interpretation.
- CLI: command-line interface.
- Historical context: explicit interpretive conditions such as calendar, place, unit system or rule version.
- Gap: the reason why something recorded could not be used for an answer.
- Grounds of an answer: the interpretations it rests on.
- Grounds of an interpretation: the reasons its author gives.
- Interpretation: one or more claims with their author, evidence and assumptions. They stand and fall together.
- Ivory KLEIO: the project and intended research environment. KLEIO expands to Knowledge-Led Exploration, Interpretation and Operationalisation of Historical Information. The repository name is `ivory-kleio`.
- Ivory: the historical-information research programme studied by this project.
- Kleio: the source-oriented historical computing system referenced by the project name. Compatibility with its formats would require a separately specified feature.
- Kernel: the part of the program that defines what records and answers mean. Storage and indexes serve it.
- Native engine: storage, indexes and question processing that work on claims, grounds and contradictions directly.
- Prototype: the general kernel described in the core model. The year experiment preceded it.
- Planted fault: a mistake put into a copy of the code on purpose, to see whether a check notices it.
- LLM: large language model.
- Reference model: an executable, inspectable implementation of specified behavior used to assess alternatives.
- Deterministic operation: equal validated input and declared context produce equal structured output under the same rule version. Its output can retain uncertainty about the represented event.
- Test oracle: an independently specified expected outcome or reference representation used to judge the implementation.
- Revision: the state of a database after a commit. Earlier revisions can still be asked.
- Selection: the interpretations the engine takes into account for one question.
- Source uncertainty: underdetermination or vagueness in historical evidence and its interpretation. It is distinct from uncertainty in a machine extraction.
- Token: a candidate term from the source literature whose precise role will be reconstructed before adoption.
- Trace: a wording or a material feature at a stated place in a source.
- View: the interpretations that count for a question, either all open ones or those a person has adopted.
