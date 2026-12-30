---
title: Historical information as an interpretation result
project:
  name: Ivory KLEIO
  repository: https://github.com/DigitalHumanitiesCraft/ivory-kleio
method:
  name: Promptotyping
  url: https://lisa.gerda-henkel-stiftung.de/digitale_geschichte_pollin
template:
  name: Domain knowledge template
  version: "0.3"
  url: https://dhcraft.org/Promptotyping/templates/domain-knowledge.md
status: draft
language: en
created: 2026-12-30
updated: 2026-12-30
related: [project, requirements-integration, core-model, research-methodology]
---

# Historical information as an interpretation result

The project owner decided the criterion for historical information on 2026-12-30. This variant proposes how to represent it. The [core model](core-model.md) remains the reference for the running program.

## Definition and evidence

Historical information is a result whose content derives directly or indirectly from a historical source, whether humans, AI systems or both produce it.

The criterion applies before any review or adoption. A historical source can be a manuscript, an oral account, wear on a threshold or a digital record. The inquiry determines what serves as a source. An unreviewed AI transcription of a ledger page and a date extracted from that transcription are both historical information. Each has its own provenance. Either may be wrong.

### Earlier definition

The earlier working definition in this variant was “Historical information is a revisable result in which people reconstruct some aspect of the past through context-sensitive, critical interpretation of traces or earlier interpretations, accounting for material uncertainty and competing readings.” It made human critical judgement a condition of membership. The decision above supersedes that condition.

The [dissertation](https://unipub.uni-graz.at/obvugrhs/download/pdf/12127700), §3.6, p. 55, describes “contextualised interpretations of past events, conditions or states”. The full definition also specifies human agency, critical analysis of fragmentary sources, temporal, cultural and social contexts, uncertainty, multiple perspectives, provisionality and the power of sources to invalidate unsupported interpretations. Page 54 treats the infological equation as an abstraction. The [dissertation reading](../research-artefacts/reading-notes/dissertation-requirements.md) identifies the representation. The definition on p. 55, the close of p. 54 and the opening of p. 56 were checked again against the same PDF.

The new criterion extends the dissertation's account. Source criticism, context, uncertainty and alternative readings matter when assessing a result and deciding how to use it. A missing identifier, an unknown author or an incomplete production record may limit what we can establish about its origin.

The [source review](../research-artefacts/reading-notes/initial-source-record.md#model-review) motivates the distinction between signs, readings and further uses. The formalisation below is a project proposal.

## A finite representation

Use disjoint sorts for addresses of evidence B, production acts E (including mechanical proposals and assumptions), recorded candidates U, grounds G, and typed contents Y = ⨆ₛ Yₛ. An address identifies a version and a region, possibly discontinuous. A result can be a proposition, a route with spatial uncertainty, or an ordering with ties. The type fixes what counts as its meaningful content. Layout alone need not contribute. A proposition that an event was possible differs from uncertainty about whether it happened.

Each h ∈ U has act(h) ∈ E and content(h) ∈ Y. One act may yield several results. Separate acts can yield equal contents. Compare contents under an explicit criterion, such as route equivalence at a stated resolution. Neither identical wording nor matching metadata identifies an act. A second argument for an existing result adds a ground. A new judgement with the same content can instead produce a new result. Revising content creates a new result linked to its predecessor.

For recorded input descriptions X = D × K × C × A × M × T, the components describe evidence used, prior knowledge, context, participating agents, method and temporal context. D consists of finite sets of role-labelled references into B ⊔ U. Record a partial map origin: U ⇀ X for the input description at production of each result. Require a strict partial order ≺ on production acts. If origin(h) uses an earlier result u as an input, act(u) ≺ act(h). This condition applies to all production dependencies, including those recorded as background knowledge. Joint outputs may share inputs, but cannot be each other's production inputs. If order cannot be established, leave the dependency unresolved. A reference in the content is not a production dependency. A later justification cannot change that history. Distinguish the time described, production of the evidence, interpretation and database revision. Unknowns in the description do not require invented values. R = {(origin(h), content(h)) | h ∈ dom(origin)} ⊆ X × Y associates descriptions with observed contents. F(x) = {y ∈ Y | (x,y) ∈ R} is equivalent to R. This projection forgets occurrences, joint compatibility and grounds. F(x) = ∅ means that no assignment of an output to x is recorded. An output with unknown origin may still exist. It cannot establish historical absence. Deterministic execution under fixed rules is a separate operation.

## Source derivation

For a given inquiry, H ⊆ U comprises the results whose content derives from a historical source. For an indirect derivation, trace the particular contribution used at each step back to the source. A result can serve as input to further interpretation. Its different components can have different origins.

For example, a calendar conversion draws on a recorded date and an assumed calendar. The converted date derives from the entry under that assumption. Extracting the calendar name alone reproduces only the assumption. The source contribution to the date does not extend to the calendar name.

The order of production constrains possible derivations. Establishing one requires a connection between the contents at each step. If documentation is incomplete, the origin may remain unresolved.

### Provenance, validity and adoption

- Provenance records how a result came about. For each production act record the participants and their roles where known. A researcher may select a page, an AI system transcribe it, a second system extract dates and a researcher correct one reading. Preserve the earlier outputs. Human Agency and AI participation can coexist in one act. Whether AI participation warrants the term *AI Agency* remains a theoretical hypothesis.
- Validity concerns what the evidence warrants in a given view and revision. Mistaking a faded digit for another digit still yields a source-derived reading. Evidence may rule it out. The consequences for a calculation depend on whether it has other grounds.
- Adoption records who accepted which result, when and on what grounds. A review may end without adoption. A change of adoption can change a researcher's view. Neither adoption nor rejection changes the origin of a result.

## Support under revision

Each ground g has a target z(g) ∈ U, a finite set P(g) ⊆ U of jointly required substantive premises, and references to evidence, rules and assumptions. Multiple grounds for a target are alternative arguments. Preserve common ancestry, since two reports copying a lost document need not give independent confirmation. A reference to a prior statement as an object requires evidence of its occurrence. It does not import the statement as a premise. A record of a claim alone cannot prove its authorship or circulation.

Keep a premise about a particular result tied to that occurrence. For a premise about a date, record separate grounds for each justified substitution at the required precision, calendar, referent and scope. If either dating can support the age calculation, encode both arguments. If the question is what one particular scholar concluded, no substitution follows. Equality of strings never licenses a substitution.

Fix a revision and a coherent view v, including explicit assumptions and decisions about applicable rules, conflicts and counterevidence. Let Gᵥ contain the grounds enabled in that view after checking those conditions. A base ground needs independent evidence or a declared assumption. A purely hypothetical premise remains conditional. For positive dependencies compute

S₀ = ∅,   Sₙ₊₁ = Sₙ ∪ {z(g) | g ∈ Gᵥ and P(g) ⊆ Sₙ}.

The increasing sequence stabilises after at most |U| strict increases. Every added result has a finite argument by induction on its first stage. Every closed set contains each stage, so the limit is least. S∞ is the stable set. H ∩ S∞ gives historical results derivable under the assumptions of this view. For current evidential support repeat the calculation with a subset Gᵉᵥ ⊆ Gᵥ retaining only independently warranted base grounds and rules whose application is warranted without auxiliary hypotheses, yielding Sᵉ ⊆ S∞. Here a warranted ground requires a documented evidential connection for every necessary input, or for base grounds an independently assessed trace. Retain the grounds and their conditions. H ∩ (S∞ ∖ Sᵉ) contains results derivable in the view for which no argument meets the stricter evidential test there. Inspect the grounds to distinguish an explicit additional assumption from missing documentation. For example, a date retained as a simulation assumption after withdrawal of its sole warrant can still be computed with, but no longer belongs to Sᵉ. If it is later independently substantiated, the evidential calculation admits it again. Keep all enabled arguments with supported premises, including when a second argument changes no content. For explanation, a path revisiting the same result supplies no independent foundation. Never combine premises across incompatible views.

Recompute for each changed view. With A depending on B and B on A, neither follows until one has a separate foundation. Withdrawing that foundation removes both unless another survives. Content may refer to itself. A later interpretation can reconsider an earlier one without a cycle in production, even when the order of cataloguing differs. Rejecting a reading leaves its occurrence available. Support, endorsement and truth are distinct. Report inconsistency only if an exhaustive check of a specified nonempty space rejects every view by contradiction. Missing decisions or incomplete exploration leave coverage open. Never infer every answer by vacuity. The calculation does not decide which counterevidence defeats a ground or resolve recursion through negation.

### Conditions in content and in a view

Give a conditional reconstruction its own content type. For example, “if Julian, the entry corresponds to date X” and “the entry corresponds to date X” have different targets. The former can be warranted in Sᵉ by the reading and the justified conversion procedure without asserting that this writer used the Julian calendar. To derive the latter by this route requires a further ground with both the conditional result and the calendar assignment as premises. A merely assumed assignment licenses this step only in S∞. If a separate warrant for the assignment is available in this view, the unconditional result can enter Sᵉ. No rule automatically drops a condition or derives a conditional from a failed search.

## Boundary tests

- Wear on a threshold may support a former route in the light of building phases. Neither the wear nor a present measurement alone supplies that reconstruction. Communicative intent is unnecessary. A map can express the route without a sentence.
- A current weather reading used only for a forecast has no historical source role in that task. The same record may later serve as a source in a history of climate observation.
- A mistaken reading derives from the source. A hallucinated detail has no such derivation. Supplying the source as input cannot establish the link, and missing documentation alone cannot disprove it.
- A failed search first describes a retrieval attempt. To infer an absent register entry, assess coverage and retrieval. To infer that an event did not occur, also justify expected registration and survival. Without those warrants the event stays open.
- An AI system reads a date, extracts its year and converts it under an assumed calendar. All three source-derived results qualify before review. Presenting one possible calendar as certain may be unwarranted. A correct conversion alone cannot decide which calendar a writer used.
- Compatible roles of one person can coexist. Exclusive birth dates under a single-date rule require separate views. Two scholars can independently support the same date. Defeating one argument leaves the other available.
- A document may describe a journey that never happened. Reporting what it describes, accepting the itinerary and attributing an intention to deceive are three different judgements.

## Open boundary

What role does context play in deriving historical information? In particular, when does it contribute to the meaning of the result, and when does it only help evaluate that result?
