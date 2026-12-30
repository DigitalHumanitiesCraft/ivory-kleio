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

The [source criterion](specification.md#adr-06-source-derivation-defines-historical-information), [question-relative novelty](specification.md#adr-07-occurrences-and-new-content) and [distinction between occurrence, content and reference](specification.md#adr-08-occurrence-content-and-reference) are settled. The formalisation below is a proposal. The [core model](core-model.md#present-prototype) distinguishes agreed behaviour from the running program.

## Definition and evidence

Historical information is a result whose content derives directly or indirectly from a historical source, whether humans, AI systems or both produce it.

The [earlier definition and dissertation passage](#earlier-definition) explain the change in the role of human judgement.

A researcher selects a ledger page. One AI system transcribes it and another extracts a date. Both results qualify before review. Each can become data for a further interpretation. Either may be wrong.

### Provenance, validity and adoption

| Question | What to keep distinct |
|---|---|
| How did the result arise? | Record the source, production act and participants with their roles where known. Human Agency and AI participation can coexist. *AI Agency* remains a theoretical hypothesis. |
| What warrants it here? | Assess the grounds for each reading in a specified view and revision. An erroneous reading can still derive from the source. |
| Who accepts it? | Record who adopted which result, when and why. A review may end without adoption. Rejection changes no production history. |

## Transformation and meaning

The [primary texts](../research-artefacts/reading-notes/initial-source-record.md#transformation-and-meaning) distinguish what a recipient learns, what an operation produces and which signs survive a change of representation. The project keeps two questions separate.

- **Occurrences.** A faithful copy is another occurrence with its own provenance. A thousand copies count a thousand times, even if they repeat one reading and depend on one witness.
- **Added content.** Compare the output with a stated baseline for a given question. The inputs show what this operation made explicit. The previous research collection shows what the result adds to that collection. A copy can preserve every word and supply new evidence of circulation.

Preserve each occurrence with its own provenance. New historical content is always relative to the question. Recognising a sign or spatial relation can suffice. Whether a reader learns something is a separate question.

### Examples and counterexamples

These are proposed expectations for the model review. The thought experiments do not establish historical facts.

| Question and baseline | Example and expected result | Counterexample and expected result |
|---|---|---|
| Copy. Compare the wording with the original transcription. | A lossless change of encoding preserves the characters. Another file exists, with no added wording. | A copy drops a marginal word. Wording differs by omission, with no new word. If the question concerns circulation, a separately documented act of copying adds a fact about transmission. |
| Transcription. Compare explicit character readings at one location. | Against the same image with no recorded letter assignments, two independent transcriptions each make the letter explicit before review. | Against a collection already containing the first transcription, the identical second reading adds no character content. A previously unrecorded competing letter adds an alternative. |
| Reuse. Compare proposed unit assignments with a transcription of an amount. | Interpreting a repetition mark as repeating the preceding unit adds a relation. The transcription becomes input to that inference. | Exporting an already explicit unit assignment to another format preserves that relation. A new interpretation of the same marks under changed background knowledge would be a different act. |
| Context. Compare what is asserted about a note. | Linking a marginal text to a particular line adds a relation if the earlier record only described their positions. | Independent confirmation of an already recorded link strengthens its grounds. Its endpoints and meaning remain the same. |

## A finite representation

For one inquiry use disjoint sorts. Split a mixed record into results at the level of the contributions under examination.

| Symbol | Role |
|---|---|
| B | Addresses of evidence, each specifying a version and a possibly discontinuous region |
| E | Production acts, including machine operations and the introduction of assumptions |
| U | Recorded result occurrences, including proposals and assumptions |
| Y = ⨆ₛ Yₛ | Typed contents, including propositions, routes with spatial uncertainty and orderings with ties |
| G | Grounds offered for a result |

Each u ∈ U has act(u) ∈ E and content(u) ∈ Y. One act may yield several results. Independent readings can have equal content. Matching words or metadata cannot identify an act. An additional argument can support the same result. A correction creates a new result linked to its predecessor.

Let X = D × K × C × A × M × T describe inputs, prior knowledge, context, participants, method and temporal context. D consists of finite sets of role-labelled references into B ⊔ U. Record origin: U ⇀ X where known. Distinguish the time described, production of the evidence, interpretation and database revision.

Production acts have a strict partial order ≺. If u supplies any input to v, including background knowledge, require act(u) ≺ act(v). Joint outputs can share inputs. They cannot supply each other. Leave uncertain dependencies unresolved. Content can refer to itself. Cataloguing order and later arguments cannot change production order.

The relation R = {(origin(u), content(u)) | u ∈ dom(origin)} ⊆ X × Y and the set-valued map F(x) = {y ∈ Y | (x,y) ∈ R} encode the same projection. Both lose occurrence identity, joint compatibility and grounds. F(x) = ∅ means that no output is recorded against x. An output of unknown origin may exist. No historical absence follows. Deterministic execution under fixed rules is a separate operation.

## Source derivation

Let Bₛ ⊆ B identify sources for this inquiry and Anc(u) ⊆ Bₛ the direct and indirect sources used to produce u. Define L ⊆ Bₛ × U. L(b,u) holds when b ∈ Anc(u) and a contribution of b persists in the content of u through the whole derivation.

H = {u ∈ U | ∃ b ∈ Bₛ, L(b,u)}.

H denotes historical results. Assessing persistence requires substantive judgement. An incomplete record can leave membership unresolved. Two tests show why a path through the inputs alone is insufficient.

- Converting a transcribed date under an assumed calendar uses the source. Extracting the calendar name alone reproduces the assumption.
- Given source year b and chosen target year a, the gap a − b depends on b. Adding b back recovers only the chosen target. The source year remains in the history of the calculation.

### Comparing contents

Fix a question q and a domain V of representations and results with U ⊆ V. For content comparison, choose a finite baseline R₀ ⊆ V. Use the actual inputs for a question about the operation, or the relevant collection at a named earlier revision for a question about the collection. State which comparison is intended.

Count occurrences separately. Let O₀ ⊆ O₁ ⊆ U record all occurrence identities seen in the collection up to two successive revisions, including withdrawn results. A repeated reference to an existing occurrence cannot add it a second time. An older transcription newly entered in the collection can be new there while its production predates both revisions.

The partial map C_q: V ⇀ ℘ᶠⁱⁿ(Y_q) assigns the distinctions each item expresses in a shared domain Y_q. State units, precision, referent, context, scope and modality as relevant. A distinction may itself be structured, such as a route or an exclusive choice. Include provenance only where q calls for it. Compare explicit content before drawing further inferences.

| Test | Criterion |
|---|---|
| Historical occurrence first recorded in the collection | v ∈ H ∩ (O₁ ∖ O₀), provided the recording history is known |
| Equivalent content for q | C_q(u) = C_q(v) |
| Added content for q | Δ_q(v,R₀) = C_q(v) ∖ ⋃{C_q(u) ∣ u ∈ R₀} is nonempty |
| Loss relative to one input u | C_q(u) ∖ C_q(v) is nonempty, even if something else was added |

Apply the same criterion on both sides. For historical content include only source-derived distinctions. A year first assumed freely and later read in a source then counts as an addition. For a question about strings in the notes, the digits may already be present. If a necessary description, attribution or baseline is unresolved, leave the comparison undetermined. Reserve ∅ for an examined item expressing no relevant distinction.

Suppose two records each identify one letter at its position. A joint export repeats both assignments. It differs from each input but adds nothing relative to both together. Identifying the pair as an abbreviation adds a relation if q includes abbreviations.

## Support under revision

A ground g ∈ G has target z(g) ∈ U, jointly required premises P(g) ⊆ U and references to evidence, rules and assumptions. Multiple grounds offer alternative arguments. Preserve shared ancestry. Two copies of a lost document need not give independent confirmation.

- Citing a claim as an object requires evidence of its occurrence. This neither assumes its truth nor proves authorship or circulation.
- A premise about a particular reading requires that occurrence. A calculation may admit another dating under matching precision, calendar, referent and scope. Record a separate argument for each justified substitution. Matching strings alone are insufficient.

Fix a revision and a coherent view v. Select Gᵥ ⊆ G by assessing rules, assumptions, conflicts and counterevidence in that view. Require independent evidence or a declared assumption for each base ground. For finite U and positive dependencies compute

S₀ = ∅,   Sₙ₊₁ = Sₙ ∪ {z(g) | g ∈ Gᵥ and P(g) ⊆ Sₙ}.

After at most |U| strict increases the sequence stabilises at S∞. Each result has a finite argument by induction on its first stage. Every closed set contains each stage, so the limit is least. Retain all enabled arguments with supported premises. A cycle offers no independent foundation. If A and B require each other, withdrawing their only separate foundation removes both on recomputation.

| Question | Answer in this view |
|---|---|
| What follows under the assumptions? | H ∩ S∞ |
| What has evidential support? | H ∩ Sᵉ, recomputing with Gᵉᵥ ⊆ Gᵥ restricted to independently assessed base evidence and warranted rules with documented connections to all necessary inputs, without auxiliary hypotheses |
| What follows only under the weaker test? | H ∩ (S∞ ∖ Sᵉ). Inspect the grounds to distinguish additional assumptions from missing documentation. |

A researcher may retain a disputed date as a simulation assumption after withdrawing its sole warrant. Independent evidence may later restore it to Sᵉ. Recompute each view separately. Never combine incompatible premises. Report inconsistency only after contradictions exclude every view in a specified nonempty space checked exhaustively. Otherwise incomplete exploration leaves coverage open. An empty set of views licenses no arbitrary conclusion. The calculation settles neither defeat by counterevidence nor recursion through negation.

### Conditions in content and in a view

“If Julian, the entry corresponds to date X” can have evidential support through the reading and a justified conversion. “The entry corresponds to date X” requires a further calendar assignment on this route. An assumed assignment suffices only for S∞ unless another argument warrants the conclusion. A failed search licenses neither a conditional nor removal of a condition.

### Correction without retrospective adoption

Suppose an AI system reads a mark as 4 and a researcher adopts that reading. A new image leads the researcher to propose 14. This is a hypothetical correction, independent of any proposed emendation in Stagville.

- The old image, production act, reading and adoption at the earlier revision remain identifiable. The new image and act have separate provenance. The two readings differ for a question about digits.
- The original grounds remain inspectable. A new assessment may defeat them. Recheck each argument that used 4. A conclusion with an independent argument may survive unchanged.
- Proposing 14 neither withdraws the earlier adoption nor adopts 14. A later decision can change the active view. Record its grounds and preserve the previous decision.

## Boundary tests

- Wear on a threshold may support a former route in the light of building phases. Neither the wear nor a present measurement alone supplies that reconstruction. Communicative intent is unnecessary. A map can express the route without a sentence.
- A current weather reading used only for a forecast has no historical source role in that task. The same record may later serve as a source in a history of climate observation.
- A mistaken reading derives from the source. A hallucinated detail has no such derivation. Supplying the source as input cannot establish the link, and missing documentation alone cannot disprove it.
- A failed search first describes a retrieval attempt. To infer an absent register entry, assess coverage and retrieval. To infer that an event did not occur, also justify expected registration and survival. Without those warrants the event stays open.
- An AI system reads a date, extracts its year and converts it under an assumed calendar. All three source-derived results qualify before review. Presenting one possible calendar as certain may be unwarranted. A correct conversion alone cannot decide which calendar a writer used.
- Compatible roles of one person can coexist. Exclusive birth dates under a single-date rule require separate views. Two scholars can independently support the same date. Defeating one argument leaves the other available.
- A document may describe a journey that never happened. Reporting what it describes, accepting the itinerary and attributing an intention to deceive are three different judgements.
- A proposition about possibilities open to a past actor differs from a researcher's uncertainty today. Record whose possibilities are at issue.

## Earlier definition

The earlier working definition in this variant was “Historical information is a revisable result in which people reconstruct some aspect of the past through context-sensitive, critical interpretation of traces or earlier interpretations, accounting for material uncertainty and competing readings.” It made human critical judgement a condition of membership. The decision above supersedes that condition.

The [dissertation](https://unipub.uni-graz.at/obvugrhs/download/pdf/12127700), §3.6, p. 55, describes “contextualised interpretations of past events, conditions or states”. The full definition also specifies human agency, critical analysis of fragmentary sources, temporal, cultural and social contexts, uncertainty, multiple perspectives, provisionality and the power of sources to invalidate unsupported interpretations. Page 54 treats the infological equation as an abstraction. The [dissertation reading](../research-artefacts/reading-notes/dissertation-requirements.md) identifies the representation. The definition on p. 55, the close of p. 54 and the opening of p. 56 were checked again against the same PDF.

The new criterion extends the dissertation's account. Source criticism, context, uncertainty and alternative readings matter when assessing a result and deciding how to use it. A missing identifier, an unknown author or an incomplete production record may limit what we can establish about its origin.

The [source review](../research-artefacts/reading-notes/initial-source-record.md#model-review) motivates the distinction between signs, readings and further uses. The formalisation here is a project proposal.

## Occurrence identity

The [whole delivery check](journal.md#2026-12-30-regesta-and-register) covers the supplied Regesta Imperii IV,2 regesta and register together. The records describe an editorial representation. The surviving documents, editorial records, register associations and subsequent interpretations each have their own units of comparison.

Every pair of exactly repeated register rows in this delivery points to the same ambiguous citation, `RI IV,2,2 n. 1520a`. Two regesta have that citation, different identifiers (`uid` 134544 and 134545) and different summaries. The register gives the citation. It cannot by itself assign either row of a pair to either regest.

| Question for the complete delivery | What a repeated row adds |
|---|---|
| Where does this sequence of field values occur? | Another position in the register export, with its own address. |
| Which distinct field values occur together? | The second occurrence adds no new combination. |
| Which regest does the row refer to? | Both candidates remain. Two rows and two targets do not imply a one-to-one assignment. |
| How many independent historical attestations exist? | The export alone cannot settle this. Repetition may arise in transmission, editorial work or export. |

The [reverse question](journal.md#2026-12-30-register-ids-and-their-supporting-occurrences) asks which register IDs cite each regest. Suppose each occurrence refers to exactly one candidate. Assign one occurrence of a repeated pair to each regest. Exchanging the assignments preserves both lists of IDs and changes the source row supporting each inclusion. Assign both occurrences to the same regest and the other loses that ID. Thus even complete agreement on the lists leaves open which occurrence refers to which regest. The premise that each occurrence has exactly one target belongs to the experiment.

### Proposed representation of reference

Apply [ADR-08](specification.md#adr-08-occurrence-content-and-reference) to a fixed source version. Let Ω = Bₒ ⊔ U, where Bₒ ⊆ B addresses the source occurrences distinguished for this inquiry and U contains recorded result occurrences. Include Ω in the comparison domain V. Let Tᵣ be the possible targets. An identification i ∈ U expresses a typed claim refers(o,t) with o ∈ Ω and t ∈ Tᵣ. Separate claims about the same target can have different grounds and histories.

For a revision and view v, let Iᵥ be the identifications that hold there. Then Targetsᵥ(o) = {t ∈ Tᵣ | ∃ i ∈ Iᵥ, content(i) = refers(o,t)}. Keep the claims and their grounds alongside this projection. An empty set alone cannot distinguish an unexamined citation from one whose proposed identifications were all rejected.

The identity of o is independent of Targetsᵥ(o). In the [whole corpus check](journal.md#2026-12-30-reference-revision-check), a question about the citation reads the exported string even after all links are set aside. A question about which regest it denotes requires interpretation. A match of strings supplies a candidate. It cannot settle that interpretation on its own.

Reading the same file twice can yield two processing acts while preserving the original row addresses. Relating addresses across versions requires separate evidence.
