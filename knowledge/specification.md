---
title: Specification
project:
  name: Ivory KLEIO
  repository: https://github.com/DigitalHumanitiesCraft/ivory-kleio
method:
  name: Promptotyping
  url: https://lisa.gerda-henkel-stiftung.de/digitale_geschichte_pollin
template:
  name: Specification template
  version: "0.3"
  url: https://dhcraft.org/Promptotyping/templates/specification.md
status: draft
language: en
created: 2026-09-05
updated: 2026-12-30
related: [agent-interface-specification, project, core-model, notation, temporal-specification, research-methodology, architecture, testing]
---

# Specification

This document states what the database is to do, for whom, and what has been decided about it. Requirements and stories change slowly and are proposals until researchers adopt them, while decisions are only added. The [requirements integration](requirements-integration.md) connects H01–H11 to the dissertation, the R representation requirements and existing examples. The H01–H11 entries remain requirement candidates. Each needs a precise source passage or an explicit project rationale, defined scope and observable acceptance behavior before adoption as a domain baseline. [Research methodology](research-methodology.md) governs that transition.

## Requirements

| ID | Candidate behavior | Initial basis | Acceptance direction |
|---|---|---|---|
| H01 | Address source representation and interpretation separately | Dissertation context and project inference | Trace a result to a source location and selected interpretation |
| H02 | Distinguish forms of underdetermination | Selected passages of Thaller 2020 | Keep exclusive alternatives, intervals, unknown and not-applicable values distinguishable |
| H03 | Evaluate operations in explicit historical context | Thaller 1991, pp. 197–200 | Report the unit, calendar or contextual rule used |
| H04 | Allow several interpretations of a source token | Selected passages of Thaller 2020 | Apply distinct interpretations while retaining their shared source reference |
| H05 | Specify uncertainty through computation and conditional execution | Thaller 2020 and project inference | State the meaning and limits of each supported operation chain |
| H06 | Preserve dependencies and exclusion between hypotheses | Project inference to check against the corpus | Avoid combinations forbidden by shared assumptions or mutual exclusion |
| H07 | Preserve revisions and competing scholarly perspectives | Project requirement | Locate affected derivations and retrieve earlier research states |
| H08 | Restore stored results with their semantics | Project requirement related to persistent-information literature | Reopen a collection and reproduce a specified query under the same context |
| H09 | Attribute machine proposals and subsequent decisions | Project requirement from the harness discussion | Identify the generating activity, evidence and later decisions |
| H10 | Distinguish extraction uncertainty from historical uncertainty | Project requirement | Preserve both dimensions without equating model confidence with historical validity |
| H11 | Expose inspectable, typed operations to an agent harness | Project requirement | Validate a proposed operation and context, and retain its actual result |

The [corpus inventory](../research-artefacts/corpus.csv) identifies consulted representations and reading states. These candidates are a project synthesis. Full source analysis remains pending.

## State of the prototype

The assessment of 2026-12-27 draws on the code and its [rule tests](../tests/rules.rs). The entries on revision, reproduction and attribution incorporate the [native checks](journal.md#2026-12-30-native-revision-and-evidence) of 2026-12-30. These technical assessments are separate from scholarly acceptance.

| ID | State | What the prototype does and lacks |
|---|---|---|
| H01 | Met | Source, trace and interpretation are separate records. In the [correction test](../tests/recording.rs) both readings cite the same digit region. The [ledger case](core-model.md#what-can-be-disputed-independently) still puts the proposed transcription in the trace. |
| H02 | Partly | Ranges, alternatives, denial and reasons for absence are distinct. Vagueness and grades of certainty are not covered. |
| H03 | Met for recorded contexts | Units, styles of dating and standpoints limit statements and conversions. The validity of a statement has no time span of its own. |
| H04 | Met | Several interpretations cite one trace and are evaluated separately |
| H05 | Partly | Counting, sums, comparison and arithmetic keep ranges. [Repeated operands](notation.md#conditions) preserve one choice. Separate rules and different expressions can still lose a [shared dependency](core-model.md#limits). |
| H06 | Met for declared premises and choices | Combinations that cannot hold together are excluded and explained |
| H07 | Partly | A [session](notation.md#keep-questions-open) lists changes to registered questions. A [checkpoint](notation.md#resume-questions-after-closing-the-database) restores these questions and follows each intervening revision. Questions outside the saved set are beyond this check. |
| H08 | Partly | Repeat a saved question at its revision with its perspective and exclusions. [Derivation witnesses](notation.md#follow-a-derivation) identify claims, operands, intermediate results, sums, subtotals and reasons for excluding contradictory combinations. The [search path](notation.md#why-a-dispute-matters-to-the-question) explains how a dispute enters the question. Each cited record has a [location in the confirmed history](#recording-order-in-the-evidence). Some intermediate variable bindings remain implicit. The package version cannot distinguish every build. |
| H09 | Partly | Machine and human authorship, declared requester, grounds and decisions are distinct. An earlier annotation can enter the database after a later decision. Recording order gives neither a timestamp nor model invocation details. |
| H10 | Open | Doubts are recorded as alternatives, ranges or grounds. Nothing says whether they come from an extraction or from the source. |
| H11 | Partly | The [commands](notation.md#inspect-and-revise-a-result) support JSON questions, refusals and comparisons. Cross-harness evaluation and restricted writes remain open under [M5](agent-interface-specification.md). |

## Operation requirements

### A sum checked against a reference

For [Stagville Q2](../research-artefacts/cases/stagville-currency.md#q2-what-do-all-pound-amounts-in-s1-to-s4-add-up-to), a researcher can require one contribution per purchase. Name the relation in the question. Select the entries before looking up that relation or their values. Multiple proofs or proven aliases of one entry leave one operand. Equal amounts for demonstrably different purchases both contribute.

Test each combination of interpretations separately. Refuse the sum for two selected operands referring to the same target or for incompatible units. Report both causes when both apply, with the entries, the target or units and the grounds and claim positions used. Conversion can remove only the unit objection. Keep admissible alternatives and distinguish an operation refusal from a refusal to evaluate the entire question.

Missing or ambiguous references and uncertain identity leave gaps. They cannot establish a repeated target or justify a total. A missing amount must remain visible. A proven zero remains a value. Withdrawing a pairing must remove its use from the current answer and preserve the earlier report. Ordinary sums retain their contract. The explicit check applies to a single sum in a question and leaves stored rules and earlier reports unchanged.

### Relevance of a dispute

During the [first pass](engine-architecture.md#selection), a dispute outside the open choices requires at least one complete path to a side through interpretations already in scope. Sharing a premise alone is insufficient. A complete path still counts when it falls beyond the displayed grounds. Apply the same test again when another dispute expands the relevant interpretations. For a choice already in scope, keep every dispute involving one of its members, since it can rule that member out.

Completeness here concerns paths in the first pass. That pass treats numbers as unknown and collects possible contributors to a sum as context. The exact calculation has to establish the value separately. The [aggregate example](engine-architecture.md#what-is-known-and-what-may-differ) shows the consequence of recording a rule and a statement in one interpretation.

Selection, evaluation of the whole collection and a question kept across revisions must agree on relevant interpretations, conflicts and findings whenever all can answer. Changing the order of independent records must preserve those results.

For a dispute that brings additional interpretations into scope, distinguish the search path from the proof of contradiction. Start with the interpretations reached by the question in the first pass. For each enlargement record which interpretations it adds and which complete side was already in scope, which choice member was involved, or which choice was reached. Include a complete side found only on replay. The steps must reconstruct the relevant set without a missing premise or a circular step. A competing reading may prove a contradiction without having connected it to the question. Preserve that distinction on reuse, withdrawal and historical replay. Search steps explain the computation and imply no scholarly adoption.

### Evidence for each finding

For each displayed set of grounds, record one witness to the derivation. It identifies the claims used in that derivation by interpretation and zero-based position, plus any reported statements used directly. For a finding, a rule belongs to this witness only through a successful conclusion. For a subtotal, the rule identifies where the calculation stopped. Its conclusion remains unproved by that calculation. Neither an unused claim in the same interpretation nor the claims of a declared premise automatically belong to it. The interpretation still names its premises, sources and agent. Reported content alone supplies no author or endorsement.

Keep a separate witness for each combination when equal findings are merged. A count or sum needs the inputs used for its contributing items. Selection, refusal, arithmetic and the limit on displayed grounds must keep their meaning. Reproduction checks the witness in new reports and the original fields in earlier reports.

For each successful rule application in the retained proof, give the rule position, local variable values, scope, certainty and conclusion. Two uses of one rule can have different bindings. Record question bindings before projection if a variable would disappear. Keep qualifying applications separate. A failed calculation gives no conclusion for its enclosing rule. A change to these bindings counts as a change of witness even if the answer and its grounds stay the same. This does not specify a full execution trace, local bindings inside aggregate subqueries or all proofs of the same grounds.

For each retained witness, identify distinct successful calculations by rule position or question, operation, actual operands and result. Include intermediate expressions, assigned units, comparisons of ranges before narrowing and the items in a completed sum. Keep the first witness for unchanged grounds across rule rounds. A later cycle must not replace it. Repeated use of the same calculation in one proof needs one entry. A failed trial supplies no step to a successful proof.

An incomplete sum can yield a subtotal, including zero. Keep it in the gap. Record the missing entries, the grounds for membership and the actual contributions separately for each combination and outer binding. The same number and the same missing entry can recur on two pages. Preserve both derivations, including a change of witness that leaves the value and support unchanged. A missing usable amount establishes no historical zero. Uncertain membership, unresolved identity, incompatible units or mutually exclusive contexts preclude a subtotal. Changing the order of the entries must not hide a conflict of contexts. Reproduction checks the fields available in the original report version.

An expression can establish which value is absent. Keep its calculation for denials and established zero counts as well. Show fractional days exactly wherever a computed date appears. Preserve the fraction across a shift by whole years and keep separate alternatives with fractional endpoints distinct. When reproducing a version 2 report, use its original choice of witness and still check every recorded position.

A repeated amount in a narrower context adds no restriction to the same amount already established more generally. This also applies to a context nested in another. Check each reference against the scope established by membership and amounts. One entry's proposed reference cannot silently eliminate a competing reference for another entry.

When a completeness claim supports a denial and a recorded range makes the opposite possible, identify the evidence for that qualification separately. The range weakens the denial. It supplies no additional reason to deny the statement.

For each combination excluded by a contradiction, identify the combination, the reported set of interpretations, the kind of conflict and one derivation. Include the actual claim positions, reported inputs, calculations and qualifications. If removing an interpretation leaves a smaller contradiction, retain the witness for the surviving contradiction. A shared set of interpretations can exclude several combinations. Compare their witnesses independently of enumeration order, including a change of input under the same interpretation IDs. Include an interpretation that makes two scopes meet when the contradiction depends on that overlap. Without it the two separate values may both stand. Replay earlier reports against their original fields. A corrected set of conflicting interpretations must fail equality with a report that omitted a prerequisite.

Keep the disjointness constraints of the evaluated combination in force when reducing its explanation. A denial that becomes derivable only by dropping such a constraint cannot explain the original exclusion. Check the actual rule applications used in a smaller proof against the original combination. Reusing the same rule position cannot justify a switch to an unavailable binding. A wider range remains sufficient if it covers both the earlier inputs and the earlier conclusion for the same subject, scope and certainty. A derived restriction can invalidate a calculated filter in an unfinished rule round. Check the settled result of that filter. Naming an expression used only in the conclusion must leave an unconditional conflict as decisive as the inline expression. For a single-valued property, check all named values in a shared narrower scope for established differences even when the name in the narrower claim remains unidentified. A count requiring a joint scope cannot combine entries from disjoint scopes. Its failure supplies no number for a rule or contradiction.

### Recording order in the evidence

Locate every record shown in an answer at its original commit and position within that commit. Count revisions from one and positions from zero. Keep the revision of the question, the time described, the stated date of an interpretation or decision and its recording order distinct. Repeated decisions and releases remain separate even if their contents coincide. A later correction can cite the same source location without inheriting adoption of the earlier reading.

Use only the confirmed history. Check the same locations after rejection of an edit, reopening, recovery of registered questions, historical replay and reloading the export. A report that names an incorrect location must fail strict reproduction. A report issued before these locations were available can establish only the fields it recorded.

### Differences during reproduction

When a saved request can be repeated, strict reproduction must identify where its report differs. Include a location in each changed top-level section of the original report format. A change of effort must be distinguishable from a change of evidence, even when both occur. Compare missing keys separately from explicit nulls. Report the two counts for a changed effort measure. Keep source text, free text and unexpected keys supplied by a report out of the diagnostic. Preserve the saved report, the database and the strict equality test.

### Questions kept across revisions

When comparing gaps, possible identity is symmetric. Reporting that two entries may refer to one purchase in reverse order leaves the gap unchanged. A change of rate can still change the relevant interpretations. Preserve the reported order in each original answer.

H07 and H08 require a researcher to see which questions a revision affects without losing the previous result. Within a session a name fixes a question, perspective, omitted interpretations and optional requester. Only a successful commit advances the set of answers. A stale or refused edit leaves every answer and the revision unchanged. Reopening starts a new session.

After each commit the answer at the new revision must equal a fresh evaluation, including any refusal, gaps, grounds for each alternative and current evidence. Report which questions required a new search, which required a new evaluation and which changed their findings, grounds, witnesses per combination, conflicts, gaps, relevant interpretations or refusal. Distinguish a changed refusal detected during validation alone. A change to attribution, search steps or search effort alone does not change the conclusion. A newly supplied premise can answer a previously empty question. A claim about another subject with the same property should leave a local lookup untouched when it cannot affect that subject.

Count exact evaluations only when the exact pass starts. If either of two compared answers has shortened grounds, indicate that additional differences may be hidden even when the displayed lists agree.

A researcher can save the definitions of all registered questions at a revision and restore them together in an empty session. Keep their names, original text, perspectives, exclusions and requesters. Check the saved definitions and the ordered history through that revision for accidental changes. Refuse an unreadable or incompatible checkpoint, a missing revision or a different history without changing the database or registering any questions.

Recompute the baseline under the current evaluator and account for every subsequent commit in order, even when two edits cancel each other. Each event must agree with the corresponding update in a continuously open session. A named question must also be answerable at a specified earlier revision on the same terms as an independent request. A checkpoint records questions. Save original reports separately to establish what a particular run returned.

### General requirements

Each operation needs preconditions, a result vocabulary and failure behavior. Its explicit inputs, its context and the version of the evaluation determine the result. Unsupported or invalid input must remain distinguishable from a valid negative answer.

Source references and selected interpretations must remain available through supported processing. Exports must state what they preserve or approximate. Core operations must be callable independently of an LLM.

The research interface must support keyboard-accessible inspection of sources, alternatives and decisions. Review state must be understandable in text as well as through visual presentation.

The agent-facing contract must distinguish a generated proposal, formal validation and scholarly adoption. Retain actual model outputs and invocation records. A fresh invocation is a new activity and may produce a different proposal. The interpretation of a natural-language request must be visible in the proposed executable operation.

## Epics and user stories

The stories US-01 to US-07 were written by an agent on 2026-12-25 from the user workflows this section held before, the requirement candidates and the [research questions](project.md#research-questions). US-08 was added on 2026-12-27. No researcher has adopted a wording, and no occasion for adoption is documented. The repository records no conversation with a historian about the project. The only real source is one page of a store book whose entries no person has verified, so no story can yet name a real source. The examples in the stories are synthetic or generic.

"Today" gives the state of the prototype on 2026-12-27 as an agent read it. [A case file](../cases/stories.ivory) asks the questions behind US-01 to US-06 and is checked with the tests. "Met" means that the command line gives what the criterion asks for with invented records. Whether that serves a historian is for historians to say.

Historian of financial sources. This scholar works with dated and valued entries, wants to order and sum them, and has to decide what an imprecise date or a historical unit means. Evidence: first application context in [Project](project.md#material-basis). The persona is inferred from this context.

Researcher who examines an interpretation. This scholar did not make the interpretation, or made it long ago, and has to judge what a result rests on. Evidence: objectives 5 and 6 in [Project](project.md#research-purpose), H07 on competing scholarly perspectives. The persona is inferred from these objectives.

### What an imprecise date permits one to say

The question is which statements about the order of events hold although the source leaves the date open.

#### US-01 A year that competing dates allow or exclude

*As a historian of financial sources, I want to ask whether an event could have happened in a given year when the source leaves several dates open, so that I do not order events more precisely than the source allows.*

Acceptance criterion: for an event dated to one of two years and for an event dated to the span between them, the researcher asks about a year in between, receives different answers, and can lead each answer back to the wording of the source.

Status: proposal (agent), 2026-12-25. Occasion open.

Today: met. "1700 or 1710" excludes 1705 only if someone has also recorded that the event has one date. Without that claim the answer is "nothing", because the event could have happened twice.

Derivation:
- H01, H02, H05
- [Minimum prototype](#minimum-prototype)

#### US-02 Missing, open and inapplicable information

*As a historian of financial sources, I want to tell whether a value is missing in the source, left open by it or not applicable at all, so that I do not count silence as evidence.*

Acceptance criterion: in a result over several records the researcher recognises which records gave no answer and for which of these reasons.

Status: proposal (agent), 2026-12-25. Occasion open.

Today: partly met. A question for the amounts shows for each record the amount or the reason for its absence. A question for amounts in pence leaves out every other record without saying so.

Derivation:
- H02
- [Research methodology](research-methodology.md#phenomena-and-their-treatment)

### What an amount is worth in its context

The question is which amounts may be compared or summed when units and their relations depend on place and time.

#### US-03 A sum over historical units

*As a historian of financial sources, I want to sum amounts recorded in different units under a conversion I have chosen, so that I can compare payments and still see what the comparison assumes.*

Acceptance criterion: the researcher reads from a sum which entries went into it, which conversion was applied to each, and which entries could not be converted.

Status: proposal (agent), 2026-12-25. Occasion open.

Today: partly met. The answer names the entries and the rates it used, but not which rate was applied to which entry. If an entry has no rate, the program gives no sum. It names the amount it could add up and the entries left out, without saying which of them lacks a rate, is destroyed or has no price. A question limited to the others gives the sum.

Derivation:
- H03, H05
- Objective 3 in [Project](project.md#research-purpose)

### What follows when an interpretation changes

The question is which results still stand after a researcher has read a source differently.

#### US-04 Results that rest on a revised assumption

*As a historian of financial sources, I want to change an assumption and learn which of my results rested on it, so that I can correct my argument where it is affected.*

Acceptance criterion: after changing one assumption, for instance the calendar, the researcher sees a list of the affected results and can compare each before and after the change.

Status: proposal (agent), 2026-12-25. Occasion open.

An [open session](notation.md#keep-questions-open) lists affected results among the questions registered before the edit. A saved set of questions can reconstruct these changes after reopening. Use `report` with `at` to compare revisions under the registered perspective and exclusions. Save the original reports for reproduction. The [delivery check](testing.md#complete-delivery) includes a loss of grounds that leaves the value unchanged.

Derivation:
- H03, H06, H07

#### US-05 Two readings of the same source

*As a researcher who examines an interpretation, I want to set two scholars' readings of one passage against each other with their consequences, so that I can see where they really disagree.*

Acceptance criterion: for one passage the researcher sees both readings with author and grounds, asks both the same question, and returns to the state of either.

Status: proposal (agent), 2026-12-25. Occasion open.

Today: met. Both readings are answered side by side, each with the interpretations it rests on, and `why` shows author, grounds and wording.

Derivation:
- H04, H06, H07, H08

### How far a machine's proposal can be relied on

The question is what a scholar can take over from an interpretation that an LLM has proposed.

#### US-06 A proposed interpretation examined and changed

*As a historian of financial sources, I want to have an interpretation of a vague passage proposed, examine its grounds and change it, so that the decision on the source remains mine.*

Acceptance criterion: for a passage such as "about 1700" the researcher sees the wording, the proposed span and the reason for its bounds, changes the span, and finds proposal and own decision recorded apart.

Status: proposal (agent), 2026-12-25. Occasion open.

Today: partly met. The span proposed by a machine and the span decided by a person are separate records with author and grounds, and the earlier one can still be asked. No agent can add a proposal to an existing database, and its invocation is not recorded. This is milestone M5.

Derivation:
- H09, H10, H11
- Agent-facing contract in [Operation requirements](#operation-requirements)

#### US-07 A doubtful reading and a doubtful fact

*As a researcher who examines an interpretation, I want to tell whether a figure is doubtful because the machine may have misread it or because the source itself is unclear, so that I know whether to check the image or the history.*

Acceptance criterion: for two doubtful values, one from an extraction and one from an ambiguous source, the researcher names the kind of doubt of each, and no confidence of an LLM appears as historical probability.

Status: proposal (agent), 2026-12-25. Occasion open.

Today: not met. A doubt has no kind. The distinction is a requirement candidate.

Derivation:
- H10

### Asking without learning the notation

The question is whether a scholar can use the database in their own words and still know what was asked.

#### US-08 A question in one's own words

*As a historian of financial sources, I want to ask in my own language and see how my question was understood, so that I can tell a misunderstood question from a surprising answer.*

Acceptance criterion: the researcher asks in German, sees the question that was put to the database in a form they can check, corrects it if it misses the point, and receives the answer with the readings and interpretations it rests on.

Status: proposal (agent), 2026-12-27, from the project owner's request of the same day. Occasion open.

Today: not met. An LLM can call the command line, but nothing guides it. This is milestone M5.

Derivation:
- H11
- [Agent interface](agent-interface-specification.md)

### What the epics leave out

The [case catalogue](../research-artefacts/cases/catalogue/README.md) asks about disputed identity, transmission, contradiction, silence and the meaning of terms, and the prototype answers most of its questions. No story covers them, because both personas come from financial sources. Whether other historians work with such questions is to be found out in conversation with them.

Comparison with relational or graph implementations and the documentation website serve the research on the system. No story is derived from them.

## Minimum prototype

The [core model](core-model.md) and its [cases](../cases/) define the general prototype. Its storage, indexes and selection are native. A question is evaluated on the selected interpretations, or on all of them if the search for them exceeds its limit. [Testing](testing.md#prototype-acceptance) states how this is compared with an evaluation of everything. The earlier temporal experiment addresses H01, H02, one possibility predicate under H05 and a JSON round trip under H08, and its [temporal specification](temporal-specification.md) owns that contract. General historical validity and adoption of a domain baseline remain open.

## Website and later integration

[Website specification](website-specification.md) owns public learning paths and publication criteria. A later browser demonstration should call the operations of the kernel through WebAssembly. Researchers are to ask in natural language through a harness of their choice, as the owner asked on 2026-12-27. [Agent interface](agent-interface-specification.md) describes how.

## Decisions

Each decision names who took it. Later evidence may lead to a new decision, which then refers to the old one. The [journal](journal.md) records the circumstances.

### ADR-01 Historical distinctions are claims, not kinds of value

Context. The first kernel had modules for dates, amounts and transmission, and could not express most cases of the catalogue.

Choice. Rules, identity, single values and complete records are claims with an author and grounds. The kernel knows numbers, texts, dates and the Julian and Gregorian calendars. It has no concept of an event, a purchase or a descent, and which calendar applies is a claim as well.

Justification. In many of the cases the dispute concerns a rate, a style of dating or a custom, and these are rules. A rule built into the program could not be disputed.

Effect. The case catalogue can be expressed except for the points marked in the case files. What seems evident, such as that a person dies once, has to be recorded as well. An agent decided this on 2026-12-27, when the owner had asked it to set its own aim.

### ADR-02 A native engine instead of an existing database

Context. A comparison showed that SQLite can answer the ten cases tried, once a general evaluation has been added. Storage was therefore handed to SQLite at first.

Choice. Storage, indexes and the processing of questions are our own.

Justification. The owner decided on 2026-12-27 that historical information shall not be modelled on top of an existing database. This is an aim of the research and no result of the comparison.

Effect. The prototype has no foreign storage and needs no C compiler. On invented collections, storing and opening took about as long as with SQLite or less. Files were smaller for large commits and larger for many small ones. The [journal](journal.md) holds the measurements. A comparison with PostgreSQL and ProvSQL is still missing.

### ADR-03 Alternatives put forward by a machine bind a person only after adoption

Context. Alternatives bind the view of every person until they are released. A machine could thereby have changed unnoticed what a person sees.

Choice. In the view of a person, alternatives of a machine count from the moment that person adopts them.

Justification. Only persons adopt and reject. The owner agreed on 2026-12-27.

Effect. No case file gave a different answer. The open view still contains the alternatives of machines.

### ADR-04 A recorded unit survives the first pass

Context. The first pass of the evaluation replaces numbers by unknown ones. While it did the same with units, an unrelated contradiction could take away an answer.

Choice. The first pass keeps units that are recorded.

Justification. A disputed rate of the thaler says nothing about a price in guilders. The owner agreed on 2026-12-27.

Effect. Such an answer is given, and it does not mention the unrelated contradiction.

### ADR-05 A question is evaluated on what can affect it

Context. Measurements recorded in the [journal](journal.md) showed that deriving everything for every question took the time, and not reading or storing.

Choice. The indexes select the interpretations that can affect a question, and the evaluation runs on them. The evaluation of everything remains as the measure and can be called with `--everything`.

Justification. Both have to give the same answer, so every answer can be checked. The owner agreed on 2026-12-27, including one difference. A question that exceeds the limits on the whole collection may be answered on the selection. The [later disagreement](journal.md#2026-12-30-disputes-beyond-the-displayed-grounds) over shared premises was an error. The [boundary checks](../tests/disputes.rs) require agreement even when some grounds are omitted from display.

Effect. A question about one person in an invented register costs the same whatever the size of the register. In small, closely connected case files most of the content is selected. The [conditions for giving up](engine-architecture.md#points-at-which-the-design-is-given-up) await real data.

### ADR-06 Source derivation defines historical information

The owner [decided on 2026-12-30](journal.md#2026-12-30-source-derivation-and-ai-participation) that historical information is a result whose content derives directly or indirectly from a historical source, whether humans, AI systems or both produce it. The inquiry determines what serves as a source. The content must owe something to that source. Supplying a page as input alone cannot establish this connection. Missing documentation may leave it unresolved.

An unreviewed transcription and a date extracted from it can both qualify. Record who or what did each part. Assess the grounds for the reading and any decision to adopt it separately. [ADR-03](#adr-03-alternatives-put-forward-by-a-machine-bind-a-person-only-after-adoption) governs which alternatives bind a person's view.

The [research variant](interpretation-result.md) examines how to represent derivation. Its formalism and the term *AI Agency* remain proposals. This decision leaves the executable contract unchanged.

### ADR-07 Occurrences and new content

The owner [decided on 2026-12-30](journal.md#2026-12-30-occurrences-and-new-content) to preserve every occurrence with its own provenance. New content is always relative to the question asked.

Two independent transcriptions that agree on a word remain separately identifiable. Given the first transcription, the second adds no wording at that location. For a question about agreement between readers, it supplies the second observation. Agreement alone cannot establish independence.

The [proposed comparison](interpretation-result.md#comparing-contents) makes the question and the basis of comparison explicit. This decision leaves the choice of representation and comparison procedure open.

### ADR-08 Occurrence, content and reference

The owner [confirmed on 2026-12-30](journal.md#2026-12-30-occurrence-content-and-reference) that the core model distinguishes three things.

- An **occurrence** is an identifiable instance in a source representation or a result of a particular act. Each keeps its own provenance.
- **Content** is what the occurrence expresses. The question determines which distinctions matter when comparing contents under [ADR-07](#adr-07-occurrences-and-new-content).
- **Reference** is a grounded, revisable interpretation of what the occurrence refers to. Each proposed identification can be examined on its grounds.

Rejecting every identification leaves the occurrence identifiable. A register row still gives a citation even when the target of that citation is unresolved. A question about the wording can still have an answer. A question about a particular target needs a surviving warrant.

The [core model](core-model.md#what-can-be-disputed-independently) specifies the expected behaviour. The [formal representation](interpretation-result.md#occurrence-identity) remains a proposal.

## Ownership of subjects

Requirement candidates become a domain baseline through the source-analysis and review procedure in [Research methodology](research-methodology.md). Implementation evidence alone does not adopt a general historical model. The bounded temporal experiment is authorized as an executable research hypothesis.

| Subject | Owning document |
|---|---|
| Purpose, name, intended environment and licensing | [Project](project.md) |
| Proposed formalisation and comparisons of content | [Interpretation result](interpretation-result.md) |
| Meaning of records and answers | [Core model](core-model.md) |
| Written form of records and questions | [Notation](notation.md) |
| Experimental temporal behavior and version policy | [Temporal specification](temporal-specification.md) |
| Present code and website stack | [Architecture](architecture.md) |
| Native engine | [Engine architecture](engine-architecture.md) |
| How agents use the database | [Agent interface](agent-interface-specification.md) |
| Website purpose and publication criteria | [Website specification](website-specification.md) |
| Visual and interaction requirements | [Design](design.md) |
| Test procedures and evidence limits | [Testing](testing.md) |
| Coming milestones | [Plan](plan.md) |
| What is open | [Journal](journal.md#open) |
