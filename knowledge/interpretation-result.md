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

This research variant tests a definition for source-critical historical inquiry. The [core model](core-model.md) remains the reference for the running program. No implementation or adoption of this variant is implied.

## Definition and evidence

Historical information is a revisable result in which people reconstruct some aspect of the past through context-sensitive, critical interpretation of traces or earlier interpretations, accounting for material uncertainty and competing readings.

The [dissertation](https://unipub.uni-graz.at/obvugrhs/download/pdf/12127700), §3.6, p. 55, describes “contextualised interpretations of past events, conditions or states”. The full definition also specifies human agency, critical analysis of fragmentary sources, temporal, cultural and social contexts, uncertainty, multiple perspectives, provisionality and the power of sources to invalidate unsupported interpretations. Page 54 treats the infological equation as an abstraction. The [dissertation reading](../research-artefacts/reading-notes/dissertation-requirements.md) identifies the representation. The definition on p. 55, the close of p. 54 and the opening of p. 56 were checked again against the same PDF.

In this reconstruction interpretation is an activity, and information is one result of it. Context and critical judgement are constitutive. A surviving identifier, a known author, an exact date, an explicit confidence score and a database entry are documentation conditions only where a specific task requires them. The historical object may itself be an interpretation. A finding about present evidence has to be distinguished from a reconstruction of past possibilities.

The extension to unintended traces, the treatment of mediated computation and the following calculus are project hypotheses. The [source review](../research-artefacts/reading-notes/initial-source-record.md#model-review) motivates the distinction between signs, readings and further uses. It supplies no proof of the calculus.

## A finite representation

Use disjoint sorts for addresses of evidence B, production acts E (including mechanical proposals and assumptions), recorded candidates U, grounds G, and typed contents Y = ⨆ₛ Yₛ. An address identifies a version and a region, possibly discontinuous. A result can be a proposition, a route with spatial uncertainty, or an ordering with ties. The type fixes what counts as its meaningful content. Layout alone need not contribute. A proposition that an event was possible differs from uncertainty about whether it happened.

Each h ∈ U has act(h) ∈ E and content(h) ∈ Y. One act may yield several results. Separate acts can yield equal contents. Compare contents under an explicit criterion, such as route equivalence at a stated resolution. Neither identical wording nor matching metadata identifies an act. A second argument for an existing result adds a ground. A new judgement with the same content can instead produce a new result. Revising content creates a new result linked to its predecessor.

For recorded input descriptions X = D × K × C × A × M × T, the components describe evidence used, prior knowledge, context, participating agents, method and temporal context. D consists of finite sets of role-labelled references into B ⊔ U. Record a partial map origin: U ⇀ X for the input description at production of each result. Require a strict partial order ≺ on production acts. If origin(h) uses an earlier result u as an input, act(u) ≺ act(h). This condition applies to all production dependencies, including those recorded as background knowledge. Joint outputs may share inputs, but cannot be each other's production inputs. If order cannot be established, leave the dependency unresolved. A reference in the content is not a production dependency. A later justification cannot change that history. Distinguish the time described, production of the evidence, interpretation and database revision. Unknowns in the description do not require invented values. R = {(origin(h), content(h)) | h ∈ dom(origin)} ⊆ X × Y associates descriptions with observed contents. F(x) = {y ∈ Y | (x,y) ∈ R} is equivalent to R. This projection forgets occurrences, joint compatibility and grounds. F(x) = ∅ means that no assignment of an output to x is recorded. An output with unknown origin may still exist. It cannot establish historical absence. Deterministic execution under fixed rules is a separate operation.

## Admission and support

The subset H ⊆ U records results meeting the definition at production. Admission requires a past-directed reconstruction, a critically warranted connection to evidence, and human responsibility for the interpretation and its scope. It must mark relevant uncertainty and competing readings identifiable at that stage. Trace the evidential connection through a finite chain to an observation, including a critically assessed surviving report of a lost source. A bare assertion, its repetition or a declared assumption alone never qualifies. A source may be evidence for the occurrence of an assertion while giving poor grounds for its content. A later discovery can defeat support without erasing the earlier act. An undocumented act may have qualified even if we cannot establish that today. Record unresolved classifications separately from known exclusions.

If two calendars were equally well supported, silently issuing one date as certain fails the uncertainty condition. A conditional result can qualify. This test concerns the handling of known underdetermination, not infallibility. H is a scholarly classification supplied to the model. The calculus below tests support among candidates including auxiliary hypotheses, so membership in its output cannot confer historical status.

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
- A present practice can have a documented past phase. A current weather measurement without a retrospective interpretation falls outside the definition. The temporal criterion concerns the object under investigation, not the age of a file.
- A mistaken but critically argued date remains an attributable result. A fabricated date without evidential reasoning fails the definition. Its appearance in a forgery can become evidence of historical deception when the forgery and the intent have independent support.
- A failed search first describes a retrieval attempt. To infer an absent register entry, assess coverage and retrieval. To infer that an event did not occur, also justify expected registration and survival. Without those warrants the event stays open.
- Two calendars can yield two conditional dates. A justified procedure may compute each when the inputs and applicability conditions have been critically assessed. Unreviewed extraction remains a proposal. A correct conversion alone cannot decide which calendar a writer used.
- Compatible roles of one person can coexist. Exclusive birth dates under a single-date rule require separate views. Two scholars can independently support the same date. Defeating one argument leaves the other available.
- A document may describe a journey that never happened. Reporting what it describes, accepting the itinerary and attributing an intention to deceive are three different judgements.

## Open boundary

Should human source criticism of a rule, its scope and the assignment of inputs suffice for a computed historical result without individual endorsement? This variant proposes yes for licensed applications, retaining the conditions and distinguishing later endorsement. A complete semantics for narrative form, the choice of admissible views, probabilistic dependence and the adequacy of the traces in any particular inquiry remain outside the finite support calculation.
