---
title: Project scope
description: What Ivory KLEIO investigates, what is available, and where to begin.
---

Ivory KLEIO is a research project for an agentic scholarly environment built around a database kernel for historical information. It investigates how evidence, historical context and uncertainty can remain explicit through computation and revision.

## Implementation status

This website presents the research foundation, requirement candidates and synthetic acceptance cases. A bounded Rust reference model implements the temporal case and can be run from a checkout using the [example command](../generated/testing/#reference-model-acceptance). A general prototype of the kernel also runs from a checkout. The native storage engine and agent harness remain unimplemented.

The [temporal alternatives](../concepts/temporal-alternatives/) page explains one consequence of the recorded interpretation using synthetic inputs and expected results.

## A database and its scholarly tools

The intended kernel provides types and operations for historical information. Persistence and query execution will preserve their meaning across stored collections. A researcher can use that kernel directly or through an agent harness.

The [kernel and harness](../concepts/kernel-and-harness/) have different responsibilities. A model proposes interpretations and operations. The kernel evaluates declared rules. Scholarly decisions remain attributable to the researcher.

## Research documents

The [scientific proposal](../generated/proposal/) sets out the research objectives. The [specification](../generated/specification/) records requirement candidates and the bounded temporal experiment. The [source inventory](../generated/sources/) distinguishes identified works, partial reading and full analysis.

The historical information model remains open. Small experiments can accompany primary reading, while adoption of a domain baseline requires systematic reconstruction of the relevant corpus.

## The name

KLEIO expands to *Knowledge-Led Exploration, Interpretation and Operationalisation of Historical Information*. Ivory refers to the historical information programme studied by the project. Kleio connects the name to earlier source-oriented historical computing.

The repository is [DigitalHumanitiesCraft/ivory-kleio](https://github.com/DigitalHumanitiesCraft/ivory-kleio). Original text is licensed under CC BY 4.0 and code under MIT. Third-party sources retain their own terms.
