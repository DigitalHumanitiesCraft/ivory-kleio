---
title: Core model
project:
  name: Ivory KLEIO
  repository: https://github.com/DigitalHumanitiesCraft/ivory-kleio
method:
  name: Promptotyping
  url: https://lisa.gerda-henkel-stiftung.de/digitale_geschichte_pollin
template:
  name: Vorlage Specification
  version: "0.3"
  url: https://dhcraft.org/Promptotyping/promptotyping-document/specification
status: draft
language: en
created: 2026-12-27
updated: 2026-12-27
related: [specification, temporal-specification, requirements-integration, architecture, testing]
---

# Core model

The prototype database stores historical information of any kind as claims that someone derives from something transmitted. It represents five things and leaves the kinds of value, such as dates or amounts, to exchangeable modules. The owner asked on 2026-12-27 for a model of historical information in its essence, with currencies as one test case among many, and commissioned a tested prototype.

The five parts are a proposal. They were derived from the dissertation's description of historical information as contextualised and source-constrained interpretation. The ten cases below try to refute the proposal. Passing them shows that the model handles these cases and does not prove that it covers all historical information.

## Records

| Part | Records | What the kernel requires |
|---|---|---|
| Trace | `Source`, `Trace` | A trace is a wording or a material feature at a stated place in a source. Wording is kept unchanged. |
| Statement | `Statement` | It has a subject, a property and a value, can be a denial, and can be limited to contexts. Alone it has no standing. |
| Interpretation | `Agent`, `Interpretation`, `Decision` | It connects one statement with its traces and premises, and names agent, date and grounds. At least one trace or premise is required. |
| Context | `Context` | It can belong to a wider context. A statement limited to the wider one also applies in the narrower one. Units, calendars, vocabularies, places and periods are contexts. |
| Relation | premises, supersession, `Exclusion`, `Release` | Interpretations can presuppose, replace or exclude each other. |

A subject is an entity, a source or a context. Rules about the world of the source are therefore ordinary statements. That one dollar is six shillings, that a calendar is Julian, or that manuscript B copies manuscript X has evidence and an author, can be disputed and can be withdrawn.

Entities are not registered. An entity exists in the database only as the subject or object of statements, and whether two entities are one is itself a statement.

## Rules

1. Records are added and never changed. A record may refer only to earlier records, so premises cannot form a circle.
2. A commit is stored completely or not at all. Every earlier revision can be read again.
3. An interpretation falls when one of its premises is withdrawn, replaced or otherwise unusable.
4. Withdrawing and replacing change the open view. They are reserved for the author of a contribution, and for persons where a machine is the author. Others can reject an interpretation for themselves or record a different one.
5. Only persons adopt or reject. A machine can propose, and withdraw what it proposed.
6. Of a chain of replacements only the last one that stands holds. Withdrawing it puts the version before it back in force. A replacement that falls with one of its premises still replaces, so the question stays open until someone decides it.
7. Two interpretations cannot hold together if an exclusion names both, or if one denies what the other states and the denial applies in the other's contexts. A denial for a narrower context is an exception and contradicts nothing.
8. An exclusion passes to whatever replaces its members, unless the replacement agrees with the other side. It binds every view until its author releases it, or a person where a machine is the author. Any other person can release it for their own view.
9. An interpretation whose premises cannot hold together is unusable.

## Answers

A question is asked of a view. The open view contains everything that is put forward and neither withdrawn nor replaced. The view of an agent contains what that agent has adopted and not later rejected or withdrawn. It does not change when others withdraw or replace something.

An answer is a list of findings. Each finding has a value and its supports. A support is a set of interpretations that together lead to the value, including all premises. Several supports for one value are separate routes to it. They can rest on the same trace, so only `attestation` says something about independent sources. Several findings mean that the database holds several answers, and no operation chooses between them.

Operations combine only supports that can hold together. The following outcomes stay distinct.

| Outcome | Meaning |
|---|---|
| Finding with a value | The value follows from the named interpretations. |
| `Absent` with a reason | Someone established that there is no value: destroyed, not recorded, illegible, not applicable or not found. |
| `NoStatement` | The database holds nothing usable. This says nothing about the past. |
| Other gaps | A value exists but cannot be used, because no unit, rate or calendar is stated that can hold together with it, or because its date does not exist in that calendar. |
| Incompatible | The readings of the things asked about exclude each other. |
| Refusal | The question has no meaningful answer, for example because it would count one sum twice. If the identity behind that is disputed, the refusal names both positions, and an agent's view decides. |

## Kinds of value

A kind of value implements the trait `ValueKind`. The kernel validates and compares values through it and knows no historical type.

| Module | Represents | Operations |
|---|---|---|
| `time` | A span within which any day is possible, or alternatives of which exactly one holds, in a named calendar | `falls_in` answers certain, possible, excluded or unknown. `order` compares events across the Julian and the Gregorian calendar. |
| `amount` | Exact fractions with a unit that can be unestablished or stated separately | `total` adds only along stated rates and lists what is missing. `compare` sets two amounts side by side. |
| `identity` | Statements that two entities are the same or are not, written in alphabetical direction | `same` returns the supports of both positions, also through intermediate names. |
| `term` | A term within a vocabulary | `classify` moves a term into another vocabulary only where a stated mapping applies. |
| `transmission` | Descent of sources | `attestation` groups the witnesses of a claim by common descent. |

Text, references to entities and sources, and reasons for absence are further values without operations of their own. An approximate date such as "about 1700" is stored as a span whose bounds the interpretation justifies. The wording stays in the trace.

## Acceptance cases

[The cases](../src/cases.rs) are stored by `ivory demo`. [The tests](../tests/cases.rs) state the expected answers. The money case uses the [Stagville currency contract](../research-artefacts/cases/stagville-currency.md), whose entries no person has verified. All others are invented and marked as synthetic, and most follow scenarios of [hist-info-model](https://github.com/chpollin/hist-info-model).

| Case | Question | Expected answer |
|---|---|---|
| Dating | Can the loan of "1700 or 1710" fall in 1705? Can the journey "between 1700 and 1710"? | No for the loan, possible for the journey |
| Dating | Did the departure on 20 February 1699 (Julian) precede the arrival on 25 February 1699 (Gregorian)? | No, it was later. Unknown once the calendar is no longer established. |
| Money | What do the four account columns amount to in dollars? | $642.425, which corresponds to the total of 321.4.3 on the page |
| Money | What do descriptions and columns amount to together? | Refused, because each entry records one sum twice |
| Money | What do the descriptions amount to if the double mark does not repeat the unit? | The first entry only, with three figures listed as lacking a unit |
| Money | What is the tobacco worth by its column? | $396.40 as written and $397.40 if a slip is assumed, as two findings |
| Identity | Are Hans Weber and Johannes Weber one person? | One support for and one against. Each scholar's view holds one of them. |
| Contradiction | How is Johann Meier described? | Two findings, each with its own source |
| Absence | When were four subjects born? | Four different reasons for absence, distinct from a subject without any statement |
| Changing terms | What is a "Kaufmann" of 1480 in present-day terms? | Merchant and banker in Augsburg, unmapped in Lübeck, for which no mapping was stated |
| Transmission | How many independent witnesses report the fire? | Two of three, because two manuscripts share an original |
| Material | Can the manuscript date from the 1430s? | Excluded, on the evidence of its watermark |
| Linked hypotheses | Which mother goes with which grandfather? | Two pairs, never a mixed one |
| Revision | What follows when a letter of 1705 turns up? | The earlier date of death is replaced, the conclusion about the workshop falls, and the earlier state can still be read |

## Relation to the requirements

[Specification](specification.md) owns the requirement identifiers. The prototype gives a first executable answer to sources and interpretations as separate records (H01), forms of underdetermination (H02), operations in explicit contexts (H03), several interpretations of one trace (H04), supported operation chains (H05), dependency and exclusion between hypotheses (H06), revision and competing perspectives (H07), restored results (H08) and the attribution of machine proposals and later decisions (H09). Uncertainty of an extraction (H10) and an interface for an agent (H11) are not addressed. [Requirements integration](requirements-integration.md) has not yet been revised accordingly. The [temporal specification](temporal-specification.md) remains a separate contract with its own file format.

## Limits

- Coverage. Events with several participants, spatial geometry, probability, gradual vagueness and texts with internal structure have no kind of value yet. Whether the five parts suffice for them is untested.
- Dates. Years run from 1 to 9999 and begin on 1 January. Other year beginnings have to be resolved by the interpretation. Only the Julian and the Gregorian calendar are known.
- Identity. A denial that contradicts a chain of several identities is shown by `same` beside the chain. The kernel does not treat the two as contradictory.
- Attestation. All traces cited directly count as witnesses. The model does not record whether a trace attests a value or only helps to date or read it, as a watermark catalogue does.
- Indeterminacy inside one interpretation. Amounts and terms have no span of their own. Competing amounts are separate interpretations with an exclusion.
- Exclusions and supports. A support lists interpretations. It does not list the exclusions that kept other combinations out.
- Negation. Denials prevent contradictory combinations and appear in `claims`. The other operations do not turn a denial into an answer.
- Scale. The state is held in memory and copied on every commit, and properties are found by reading all interpretations. This keeps the reference semantics simple and is unsuitable for large collections.
- Query language. Questions are asked through Rust functions. The command line covers only `claims` and `why`.
- Validity. The readings were written by an LLM agent. No scholar has adopted the model, the cases or their expected answers.
