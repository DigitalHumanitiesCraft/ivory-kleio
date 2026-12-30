---
title: Core model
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
created: 2026-12-27
updated: 2026-12-30
related: [notation, engine-architecture, specification, temporal-specification, requirements-integration, architecture, testing]
---

# Core model

The prototype database stores historical information as claims that someone makes on stated grounds, together with the rules by which people draw conclusions from them. It answers a question separately for every combination of open readings that can hold together, and names the interpretations each answer rests on. The owner asked on 2026-12-27 for a model of historical information in its essence, with currencies as one test case among many, and commissioned a tested prototype.

Events with several participants, corrections inside a text, disputed identity in a count or a date that depends on the style of dating need no concept of their own in the kernel. They need rules that are open to dispute like any other claim. This is an inference from the [case catalogue](../research-artefacts/cases/catalogue/README.md), which was written independently of the code, and no scholar has reviewed it. [ADR-01](specification.md#adr-01-historical-distinctions-are-claims-not-kinds-of-value) records the decision.

[Notation](notation.md) defines how records and questions are written.

## What can be disputed independently?

Under the [source criterion](specification.md#adr-06-source-derivation-defines-historical-information), a transcription can itself be historical information and serve as input to another reading. [Each occurrence retains its provenance](specification.md#adr-07-occurrences-and-new-content). Whether a second reading adds content depends on the question.

### Agreed principle

Under [ADR-08](specification.md#adr-08-occurrence-content-and-reference), the identity of an occurrence survives the rejection of every proposed referent. Keep the occurrence, what it expresses and the grounds for each identification distinguishable. Equal content alone cannot merge occurrences. Several proposed targets cannot multiply the underlying occurrence.

The [register comparison](interpretation-result.md#occurrence-identity) illustrates the test. Start with a citation that matches two regesta. Reject one identification, then the other. The same row, its wording and its provenance must remain accessible at each revision. A surviving candidate still needs its own grounds. With both rejected, report no established target in that view. Preserve the earlier proposals and their rejection for inspection. Absence of an accepted identification leaves the existence of a referent open.

### Present prototype

The [record definitions](../src/record.rs) give a trace a source, locator, kind and content. Two interpretations can cite that trace under separate identifiers with their own agents and grounds. A trace has no separate field for the act that produced its wording. Each interpretation groups claims that stand or fall together. The [native check](journal.md#2026-12-30-native-revision-and-evidence) separates the machine reading of a row from each candidate link. Withdrawal of a link leaves the row and its reading available. The program can compare findings for a particular question. Judging which distinctions are historically significant remains a scholarly task.

The [test](../tests/recording.rs) applies the [hypothetical correction](interpretation-result.md#correction-without-retrospective-adoption) to a synthetic entry for 1705. A machine reads 4. An editor adopts that reading. A correction dated earlier enters the database later and cites both the same region and a wider image. The open view now gives 14. The editor's view still gives 4 until the editor adopts the correction. The order of these acts in the [recorded history](specification.md#recording-order-in-the-evidence) can be checked independently of the dates supplied by their authors.

### Proposed mapping

The following mapping applies the principle to the [source readings](../research-artefacts/reading-notes/initial-source-record.md#model-review).

1. Locate a region in a particular representation of a source. The location should survive a change of transcription.
2. Attribute the reading of the marks to an agent. The same region can support competing transcriptions. A transcription becomes evidence for a further interpretation.
3. Distinguish the reading of a sign from the interpretation of its meaning in context. A unit assignment and a conversion rate can change independently.
4. Treat the identification of what an occurrence refers to as a claim. Several records may concern one object. A shared citation can also leave several candidate objects.
5. Compute under stated assumptions at a revision. An agent's proposal, a rule's result and a researcher's adoption have distinct grounds. Rejection of one derivation need not invalidate an independent one.

The [M6 case](../cases/basic-money.ivory) tests two dependencies separately. Excluding `Pairings` removes the basis for counting purchases. Excluding `Ditto` affects valuation while the purchase identities can stand. Its traces embed the proposed transcription as wording.

## Records

| Record | Content | What the kernel requires |
|---|---|---|
| Source and trace | A wording or a material feature at a stated place. Wording is kept unchanged. | The source exists |
| Agent | A person or a machine | |
| Context | A unit, a style of dating, a period, a place or a standpoint. It can belong to a wider one. | |
| Interpretation | One or more claims with their traces and premises, agent, date and grounds | A trace, a premise or an open declaration as an assumption |
| Reported statement | What a source or a person is said to have said. Nobody vouches for it. | |
| Alternatives | Interpretations of which exactly one or at most one holds | At least two members. A member that presupposes another one can never be the one that holds. |
| Decision | Adoption, rejection or withdrawal of an interpretation, or adoption of alternatives, with grounds | See rules 4, 5 and 7 |
| Release | Sets alternatives aside | See rule 7 |

All claims of one interpretation stand and fall together. What someone may want to dispute separately has to be recorded separately. Claims have seven forms.

| Claim | Meaning |
|---|---|
| Statement | A thing has a property with a value, or does not have it, possibly only within a context |
| Rule | If certain conditions hold, so does a statement |
| Identity | Two names belong to one thing, or to two |
| Single value | A property has one value for each thing |
| Distinct things | No two of these names belong to one thing |
| Disjoint contexts | No two of these contexts overlap |
| Complete record | Everything of a kind is recorded, so that what is missing is denied |

Things of the past are not registered. An event, a person, a sheet of paper or a word exists in the database only as the subject or value of claims. A sale with seven participants is a thing with seven statements. A rate, a calendar, a line of descent between manuscripts and the rule that a widow needs her heir's consent are claims with an author.

## Rules of the kernel

1. Records are added and never changed. A record refers only to earlier records, so premises cannot form a circle. What the [notation](notation.md) cannot express is refused, so that everything stored can be written out again.
2. A commit is stored completely or not at all. Every earlier revision can be read again.
3. An interpretation falls when one of its premises is withdrawn, replaced or otherwise unusable.
4. Withdrawing and replacing change the open view. They are reserved for the author, and for persons where a machine is the author. Others can reject an interpretation for themselves or record a different one.
5. Only persons adopt or reject. A machine can propose, and withdraw what it proposed.
6. Of a chain of replacements only the last one that stands holds. A replacement takes the place of its predecessor in alternatives.
7. Alternatives bind the open view and the view of every person until their author releases them. Any other person can release them for their own view, and any person can release alternatives of a machine for the open view. Whoever has adopted alternatives stays bound by them until they release them themselves. Alternatives put forward by a machine bind the view of a person only after that person has adopted them, and then until that person releases them.
8. Two names may belong to one thing unless someone says otherwise. Counting, adding and comparing take this into account. A name or a text is never a number or a date, even if the number is unknown, and a missing value equals no other value. Nothing can be said of a number or a date, so a complete record denies nothing of it either.
9. Silence is no denial and no zero, unless someone claims that a record is complete. The denial then rests on that claim. A complete record is read by name.
10. A statement for a wider context also applies in the narrower ones. A contrary statement for the narrower context therefore contradicts it. An exception has to be recorded by limiting the general statement. Contexts are taken to overlap unless someone claims that they are disjoint.
11. Units and styles of dating are never converted or guessed. Conversion needs a recorded rule or rate, and a date needs a recorded calendar and beginning of the year.

## Evaluation

The view decides which interpretations count. The open view contains everything put forward and neither withdrawn nor replaced. The view of an agent contains what that agent has adopted. A question can additionally set interpretations aside to ask what would follow without them.

The kernel then collects everything that can influence the answer, including open alternatives and whatever might contradict an interpretation the answer rests on. For each combination of alternatives it applies all rules until nothing new follows. A combination is excluded if

- something is both stated and denied where both apply,
- a reading says a property does not apply and another supplies a value where it applies,
- a property with a single value has values that cannot be reconciled, or
- two names belong both to one thing and to two.

The [report](notation.md#follow-a-derivation) gives one explanation for each combination excluded by a contradiction. It identifies the conflicting claims, the interpretations they depend on and the calculation or constraint involved. The kernel tests whether it can remove interpretations. It skips this reduction when the result depends on what is missing. Removing an entry could change a count or make a different denial follow from a complete record. If every combination fails, the answer consists of the contradictions.

The prototype combines compatible contexts when a rule joins several inputs. It checks a single value at the scopes supplied by the claims and their derivations. Consider a single-valued property with value 3 under one custom and 4 under another. The readings can stand separately. Now add a reading of 1 to 5 that applies under both customs together. In that narrower context both specific values must hold. The third reading explains why the values conflict here. Withdrawing it restores the separate findings. The same reasoning applies to names. If the two customs name demonstrably different things, leaving the name in the joint reading unidentified cannot reconcile them.

A count that relies on a common context fails when its entries require mutually exclusive contexts. For example, two entries in disjoint scopes cannot prove a count of two in their intersection. A separate denial of two remains available. A comparison that explicitly names the contexts of its inputs asks another question.

A zero inferred by exclusion inherits the contexts of the evidence excluding each candidate. A complete list can establish zero independently. A repeated observation of the same item may supply an alternative context. If there is a compatible selection of proofs of the same certainty for all counted items, their order or the spelling of a context must not turn the count into a gap. Each independently sufficient scope must remain available to a rule or denial. Two names identified as one thing can supply alternative proofs. Evidence for the identification and for a separation that excludes an otherwise matching entry belongs in the explanation. A claim of disjointness can be withdrawn. Repeating the question at an earlier revision must recover the earlier scope and grounds.

A smaller explanation of a conflict must remain possible in the original combination. In particular, removing a competing calendar or beginning of the year must not let a rule use a date that was unresolved there. A rule that applied to one entry may apply to another when a constraint is removed. The second application explains the original exclusion only if it was possible there too. A wider range can still suffice when it includes the original inputs and result of the same application.

A dispute affects an answer if what the answer rests on leads to a disputed fact. Merely sharing a premise with a dispute does not affect it, because two scholars can draw opposite conclusions from one document without doubting the document. The [search path](notation.md#why-a-dispute-matters-to-the-question) shows which readings made the dispute relevant. A separate proof identifies the claims that actually conflict under a particular combination of alternatives.

## Answers

| Part | Meaning |
|---|---|
| Finding | A value with every separate set of interpretations that leads to it, up to a limit. Certain, possible or denied under the named alternatives. |
| Relevant interpretations | Everything that can influence the answer, including what might contradict its grounds. The command line does not list them. |
| Outcome | Findings that follow under the same alternatives. The text abbreviates agreement. The [report](notation.md#inspect-and-revise-a-result) distinguishes the grounds under each combination. |
| Contradiction | A combination excluded by incompatible claims, with the grounds and one witness for the exclusion |
| Gap | Why a comparison, a calculation or a denial could not be made: an unknown style of dating, different units, a missing value, two names that might belong to one thing |
| Nothing | The database holds no answer. This says nothing about the past. |
| Refusal | The question names something no record mentions, or cannot be evaluated |

Possible means that the answer depends on a number or date that is known only as a range. No probability is attached to it.

### When a sum is justified

The question determines what is counted. Two readings of one purchase can yield two valuations. Equal prices alone say nothing about whether two purchases are identical. In each reading the kernel checks membership and identity independently of the arithmetic.

In a [sum checked against a reference](notation.md#one-amount-per-reference), the entries remain separate even when they refer to one purchase. A second proof of the same entry adds no operand. When two entries refer to one purchase, the answer identifies both and refuses the operation under that reading. Withdrawing the identification reopens the question of reference. The entries and the earlier answer remain available.

If a value is absent, a gap may show the subtotal of the remaining items, including a genuine zero. If membership or identity is uncertain, no subtotal is safe. If the quantities use different units, the answer names the units and gives no subtotal, regardless of record order. A bare number has no unit and cannot silently acquire one. A failed calculation gives no subtotal either. These checks also apply when another item lacks a value.

The [subtotal evidence](notation.md#follow-a-derivation) distinguishes membership from contribution. Suppose a page lists two entries and only one has a recorded price of 5. The subtotal is 5. A later reading of zero for the other entry would establish a total of 5. The numerical value has stayed the same while the answer to the question has changed.

An amount repeated in a narrower context still counts once. Amounts restricted to mutually exclusive contexts cannot establish a subtotal together. The same membership constraints apply to every amount. The kernel checks each reference against the joint scope of the entries and amounts before combining the scopes of the chosen links.

## Cases

[The case files](../cases/) contain records, questions and expected answers in the notation. The files beginning with `basic-` hold the first ten cases, among them the [Stagville currency case](../research-artefacts/cases/stagville-currency.md), whose entries no person has verified. [One file](../cases/stories.ivory) shows how far the user stories are met. The others implement the case catalogue. All but the Stagville case are invented and marked as synthetic. A comment `Not covered` in a case file marks what the kernel cannot express, and why.

## Relation to the requirements

[Specification](specification.md) states for each requirement how far the prototype meets it. The [temporal specification](temporal-specification.md) remains a separate contract with its own file format.

## Limits

The case files showed the following limits. Each is a property of the present prototype.

- A [repeated operand](notation.md#conditions) in a comparison or arithmetic operation uses one value. A comparison can narrow the closed bounds for later conditions. The evaluator still treats different bindings independently, even when they came from the same observation. It can also lose a dependency between different expressions, such as `?n` and `?n + 1`, or between two fresh choices containing `?n`. Two rules about the same uncertain age can separately infer "old" and "new" as possible. The answer does not establish that both can hold together.
- A contradiction excludes a combination of alternatives as a whole. If it concerns one context, the answer for other contexts under this combination is withheld as well.
- The lowest number of things is the size of the largest group in which every two are known to differ. Where the known differences form a ring, the true lower bound can be higher. Beyond 24 things the group is built up in order and can be smaller than the largest.
- Whoever has released alternatives for their own view cannot bind themselves to them again. A later adoption is accepted and has no effect.
- That two names mean one unit is taken into account where a question or rule asks for amounts in a unit (`?x price ?n [lb]`). Two amounts in units with different names cannot be compared or added.
- A question for amounts in one unit leaves out amounts in other units, missing values and dates of unknown style without mentioning them, if it only asks for the value.
- An interpretation has no grade. "Probably" can be written in the grounds and does not affect an answer.
- Who made a claim, how many independent supports a finding has, and whether a claim has been adopted cannot be asked in the notation. The answer lists the interpretations, and `why` shows their authors and traces.
- A question that rests on a false presupposition, such as the owner of a volume that did not yet exist, is answered with no or nothing. The kernel does not name the presupposition.
- A circular argument between interpretations is not recognised as a flaw if it was recorded through rules rather than premises.
- There is no condition for the highest or lowest value, for counting pairs, or for a property left open. Some of these can be expressed by a rule.
- The validity of a statement has no time span of its own. It has to be modelled through things with a beginning and an end.
- Adding over nothing gives no answer, while counting over a complete record gives zero.
- The evaluation can name more grounds than needed, and which ones depends on the order in which facts are found. [Engine architecture](engine-architecture.md#known-difficulty) gives an example.
- Everything is held in memory, and every combination of relevant alternatives is evaluated in full. A question is refused beyond 4096 combinations, 500 rounds of rules, 200,000 facts or one million steps, and at most 32 separate sets of grounds are named. The constants stand in `answer.rs` and `evaluate.rs`. Simple collections stay fast up to this limit, while long chains and many open choices reach it early. Counting thousands of things is slow, because every two of them are compared.
