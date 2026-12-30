---
title: Project
project:
  name: Ivory KLEIO
  repository: https://github.com/DigitalHumanitiesCraft/ivory-kleio
method:
  name: Promptotyping
  url: https://lisa.gerda-henkel-stiftung.de/digitale_geschichte_pollin
template:
  name: Project template
  version: "0.3"
  url: https://dhcraft.org/Promptotyping/templates/project.md
status: draft
language: en
created: 2026-09-05
updated: 2026-12-30
knowledge-sources:
  methods:
    historical-computing: https://doi.org/10.12759/hsr.suppl.29.2017.193-202
    ivory: https://ivorytower.hypotheses.org/88
  standards:
    provenance: https://www.w3.org/TR/prov-o/
    web-annotation: https://www.w3.org/TR/annotation-model/
---

# Ivory KLEIO – A Native Database Management System for Historical Information

Ivory KLEIO develops an embedded database management system in Rust. Its central research question is how the epistemic properties of historical information should shape storage, indexing, query execution and revision. Researchers should be able to reconstruct an answer at a given revision, inspect its sources and assumptions, and ask which conclusions survive when a reading is withdrawn.

Historical information derives directly or indirectly from a historical source. An AI transcription can qualify before anyone reviews it. The [source criterion](specification.md#adr-06-source-derivation-defines-historical-information) extends the [dissertation account](interpretation-result.md#earlier-definition) of critical human interpretation. Context, competing perspectives and uncertainty matter when assessing a reading. Evidence can rule one out without uniquely determining another.

Each occurrence retains its own provenance. [New content depends on the question](specification.md#adr-07-occurrences-and-new-content). Two researchers may read the same mark as the same letter. The second reading adds evidence of agreement while leaving the recorded wording unchanged. [What a passage refers to](specification.md#adr-08-occurrence-content-and-reference) remains open to revision. Even if every proposed identification fails, the passage remains identifiable.

The first product runs locally on a database file. The kernel executes its own operations directly, without SQL or SPARQL at any stage. Comparisons with other systems are separate experiments. An agent may propose readings and translate a question into inspectable notation. The kernel computes the answer under explicit assumptions. Researchers decide which interpretations to adopt.

## Material basis

The [dissertation on historical financial information](https://unipub.uni-graz.at/obvugrhs/12127700) supplies the conceptual foundation, the Bookkeeping Ontology and documented source-driven workflows. The [requirements integration](requirements-integration.md) connects these with the theoretical work in hist-info-model and the H operation candidates. Existing dissertation examples are examined before extending the source material. Their reuse as historical fixtures requires precise source locations, checked readings and reuse conditions. The executable [cases](../cases/) are invented, except one page of the Stagville store book, whose entries no person has verified.

The Ivory programme and source-oriented processing in Kleio provide the principal research starting points. The [corpus inventory](../research-artefacts/corpus.csv) records the consulted representations and their incomplete reading states. Systematic reconstruction of the relevant primary corpus precedes adoption of a domain baseline.

## Research purpose

The working hypothesis is that a shared semantic core can preserve the meaning of historical values across processing chains. Its contribution must be assessed against carefully implemented alternatives using equivalent information and rules.

The existing objectives are developed through consolidation of the dissertation, the R representation register and the H operation register. The theoretical and executable strands remain parts of the same undertaking.

1. Reconstruct the requirements of historical information from primary texts, with passage-level evidence, scope and counterexamples.
2. Specify data types and relationships that distinguish source representations, interpretations and reconstructed entities.
3. Define comparison, arithmetic, aggregation and conditional execution with explicit context and uncertainty semantics.
4. Develop a native database engine in Rust whose storage, indexes, changes and queries work on claims, grounds, readings and contradictions, and which can restore earlier research states.
5. Investigate an agentic environment in which researchers inspect proposals, compare assumptions and revise scholarly decisions.
6. Evaluate semantic preservation, auditability, modelling effort, execution performance and scholarly usability.

These objectives concern both representation and execution. A value that stores alternatives is insufficient if a later operation silently converts them to a continuous interval.

## Research questions

The specification investigates which requirements generalise across source forms, which distinctions need primitive types, and which belong to contextual rules. It also asks how competing readings, jointly applicable properties and contradictory evidence differ, how their dependencies affect operations, and how revisions identify affected results.

The database contribution is an engine that works on historical information directly. The owner decided on 2026-12-27 that this information shall not be modelled on top of an existing database, whose storage and indexes know nothing of sources, readings and contradictions. This is an aim of the research. The [comparison with SQL](../research-artefacts/sql-comparison/README.md) gives no reason for storage of our own, because the ten cases it tried could be answered in SQL once a general evaluation had been added. Whether native storage and indexes do better is to be measured, as described in the [plan](plan.md). [Engine architecture](engine-architecture.md) describes the design.

The harness contribution concerns whether model-mediated work helps researchers understand and revise interpretations over that same kernel. Formal validation establishes conformity to a declared operation. Scholarly adoption remains an attributable research decision.

## Product boundary

A database is a stored collection. A database management system provides the procedures for storing, changing and querying collections. A research tool supports activities such as source inspection or hypothesis comparison. Ivory KLEIO is the project and intended environment encompassing the kernel and its scholarly tools.

The [core model](core-model.md) describes the general prototype, and [Notation](notation.md) its query language. A small [temporal experiment](temporal-specification.md) preceded it. The [plan](plan.md) leads to the first native engine. The [public website](website-specification.md) explains and teaches the project. Its planned browser demonstration is a learning interface to a bounded operation.

Distributed synchronisation and server deployment each need a separate use case. A full scholarly editing platform is outside the initial scope.

## Standards and implementation

Rust is selected for the core. [Architecture](architecture.md) describes the present code, [Engine architecture](engine-architecture.md) the native engine.

[PROV-O](https://www.w3.org/TR/prov-o/) and the [Web Annotation Data Model](https://www.w3.org/TR/annotation-model/) are candidate interoperability references for derivations and source locations. A mapping must state what it preserves or approximates. Neither reference determines the internal representation.

## Name and publication

The [index glossary](INDEX.md#terms) owns the name and KLEIO expansion. The public repository is [DigitalHumanitiesCraft/ivory-kleio](https://github.com/DigitalHumanitiesCraft/ivory-kleio). Repository documentation and the planned website use English.

Original text uses [CC BY 4.0](../LICENSE), and code uses [MIT](../LICENSE-CODE). Third-party materials retain their own terms. The [scientific proposal](../research-artefacts/ivory-kleio-proposal.md) is a concise presentation of the maintained research purpose and specification.
