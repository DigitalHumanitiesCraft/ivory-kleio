---
title: Engine architecture
project:
  name: Ivory KLEIO
  repository: https://github.com/DigitalHumanitiesCraft/ivory-kleio
method:
  name: Promptotyping
  url: https://lisa.gerda-henkel-stiftung.de/digitale_geschichte_pollin
template:
  name: Architecture template
  version: "0.4"
  url: https://dhcraft.org/Promptotyping/templates/architecture.md
status: draft
language: en
created: 2026-12-27
updated: 2026-12-30
related: [plan, agent-interface-specification, core-model, notation, architecture, testing, specification]
---

# Engine architecture

This document describes how the native engine stores claims, finds them, selects what a question needs and updates answers after [changes](#changes). The [one pass over all readings](#all-readings-in-one-pass) remains a proposal. [Core model](core-model.md) states what records and answers mean, [Agent interface](agent-interface-specification.md) how agents use the program, and the [plan](plan.md) the order of work.

## What native means

The table gives the target operations of the native engine. The evaluation works in memory. An [open session](#changes) can reuse earlier answers. Its dependency checks can still trigger a fresh evaluation that leaves the answer unchanged.

| Operation | What the engine has to know |
|---|---|
| Store | A claim with its source, author, grounds and premises is the unit that is written, checked and read. |
| Find | Claims are found by thing, by property, and by value where it is a name or a text. |
| Trace | Everything that rests on an interpretation is found without reading the rest. |
| Change | Withdrawing or replacing an interpretation is a commit like any other, and only answers that depend on it are computed again. |
| Contradict | A contradiction is a permitted state of the collection. It is found, kept and explained. |
| Answer | An answer holds for named readings, gives its grounds, and can be asked for an earlier revision, for the view of a person or without certain interpretations. |

## Layers

```
 Pi, Codex, Claude Code or another harness        researcher
   translates a request into the notation             |
                      |                               |
 +--------------------v-------------------------------v---------+
 | Command line            text, JSON and open sessions         |
 | Notation                questions and records                |
 | Evaluation              readings, grounds, contradictions    |
 | Selection               which records can affect a question  |
 | Indexes                 can be rebuilt from the log          |
 | Log                     the only place where records live    |
 +--------------------------------------------------------------+
```

## Log

Records never change and refer only to earlier ones, so a file to which entries are only added fits them. The position of a record orders premises before what rests on them, and an earlier revision is the part of the log up to a position.

### Layout

The file consists of blocks of 4096 bytes. All numbers are little-endian. A new format needs a new version number, and a program refuses versions it does not know. The first version of this layout has the number 4, because three earlier formats existed.

| Blocks | Content |
|---|---|
| 0 and 1 | One header each. It holds a fixed mark, the format version, the last revision, the end of the log, the checksum of the last frame and a checksum of the header itself. |
| from 2 | One frame per commit, filled up to a whole number of blocks |

| Part of a frame | Content |
|---|---|
| Head | Mark, revision, length, number of names and records, checksum of the previous frame, checksum of the head |
| Body | Note, new names, records in a compact form of our own. Names and properties are defined once and then referred to by number. |
| End | Checksum over head and body, without the checksum of the head |

Because frames fill whole blocks, a new commit never writes into a block that holds a confirmed one. Every commit therefore takes at least 4096 bytes. The two headers alternate, so that revision 7 is named by the header in block 1.

The checksum is CRC-64 in the variant XZ. The head has a checksum of its own. The last checksum leaves that one out, because a checksum of this kind over data together with their own checksum has the same value whatever the data are. In a record every kind has a number and every field a fixed place, as listed in [codec.rs](../src/codec.rs). Whole numbers take seven bits for each byte. Each content has exactly one form, and the program refuses every other one by writing what it has read again and comparing.

### Commit

The program holds an exclusive lock on the file from opening to closing, so that no second program can write at the same place. A commit is at most one gibibyte long, because a damaged or sparse file could otherwise make the program reserve all memory. A commit has five steps.

1. The records are checked against the rules of the core model.
2. The frame is written after the end of the log.
3. The file is synchronised.
4. The header is written into the slot that does not hold the newest valid header, and the file is synchronised again.
5. The commit is confirmed.

If step 2, 3 or 4 fails, the outcome is reported as unknown and the program accepts no further commit until the file has been opened again. Whoever wants to repeat a commit first looks at the last revision, because the commit may have been stored.

A new file is written with both headers and synchronised, together with its directory where the operating system requires it. Until then it is not a database, and a program that finds only a part of the headers and nothing after them says that creating the file was interrupted or that the file was cut off.

### Opening

| State of the headers | Frame after the end named by the newest valid header | Result |
|---|---|---|
| Both valid | any | The newest header counts. Whatever follows is the rest of an unconfirmed commit and is ignored. |
| One invalid | complete and valid | The commit counts, since it was synchronised before its header. The program reports that the header was unreadable. |
| One invalid | missing or invalid | Damage. A header is written only after its frame has been synchronised, so a crash cannot lead to this state. If nothing at all follows the headers, creating the file was interrupted. |
| Both invalid | any | Not a database, or damage |

Any mismatch before the end of the log is damage. Damage is reported and never repaired silently.

Once everything has been read and found intact, the newest header is written again into its slot and synchronised, before the program says which commits there are. In a file without commits both headers are written again, and the directory is synchronised as well. If a commit was accepted without a readable header, its header is written into the unreadable slot. After a failed synchronisation an operating system can show content that never reached the disk, and without this step a commit that was visible after opening could still disappear. If the step fails, the file is not opened.

### Assumptions

A crash can keep any part of what was not synchronised, sector by sector. Sectors that are not being written stay as they are. A successful synchronisation keeps what it promises. Windows offers no way to synchronise a directory, so there the name of a new file is assumed to become durable together with the file. If a disk breaks one of these assumptions, a checksum can notice the damage and the lost commit cannot be restored.

A checksum notices accidental damage. Someone who changes a file on purpose can also calculate a new checksum, so protection against forgery would need signatures and is outside the first engine.

## Indexes

All indexes are derived from the log. They live in memory and grow while the log is read or a commit is added. If a commit is refused, state and indexes are built anew from the commits before it.

The [state](../src/state.rs) maps each named record to its revision and position. Decisions and releases have no IDs. Each retains its position under its own event index, so two identical decisions remain distinguishable. The [store](../src/store.rs) numbers all records in a commit before any selection for a question. Replaying a revision or resuming a session uses the same numbering. The database and checkpoint formats are unchanged.

| Search in [index.rs](../src/index.rs) | Finds | By |
|---|---|---|
| `statements` | claims and denials | property, subject and value, each of which can be left open |
| `rules_for`, `rules_about` | rules that conclude a property, and rules that look at one | property |
| `single`, `complete` | claims that a property has one value or that its record is complete | property |
| `distinct`, `disjoint` | claims that names or contexts differ | name or context |
| `dated` | statements and rules with a date | style of dating |
| `naming`, `measuring` | rules that name a thing themselves, and rules that look for amounts in a unit | name, none |
| `uses` | everything that uses a record as source, trace, premise, member or predecessor, and every decision about it or release of it | record |
| `mentions` | whether a name is known | name |

Numbers and dates are no key. A question must not leave out a claim because its number lies outside the range asked for, since that claim can contradict a reading and thereby exclude it. There is no index for ranges of numbers or for claims limited to a context, because no search needs one.

An index never decides what counts. It also finds what has been withdrawn, and the view of a person decides about each record that was found.

On the command line, `claims` finds statements by name, property and value, and `uses` lists what rests on a record.

### Text in rules

The [evaluator](../src/evaluate.rs) builds a separate index for each derived model. When rules look for several literal texts under one property and polarity, it groups the matching fact positions in subject order. An unbound subject and a fixed text can use this index. A bound subject still follows all its names. Context, identity and evidence checks run on the retrieved facts. Each round includes newly derived facts and each choice uses its own model.

The effort counters measure candidate visits after indexing. They exclude the work of building either index. Changing the visits can change [strict reproduction](notation.md#inspect-and-revise-a-result) even when the findings agree. The [register experiment](journal.md#2026-12-30-register-roles) compares both evaluation modes.

## Selection

Before evaluation the engine collects every interpretation that can affect the question. The evaluation then runs on them as it would on the whole collection. The Rust function and the [JSON report](notation.md#inspect-and-revise-a-result) return the interpretations that mattered. The text option `--effort` counts them. The search in [select.rs](../src/select.rs) follows the rules backwards from the question and knows things, texts and units only. It takes every number for any other one of the same unit, ignores contexts, and lets every comparison hold or fail.

It distinguishes two ways of taking an interpretation in.

- *Accepted* is whatever the answer can rest on, meaning what the question or a rule on the way to it meets, its premises, and the other members of an open choice to which it belongs.
- *Looked at* is whatever could contradict something accepted. It becomes accepted only if there is indeed something to contradict.

Without this distinction a search in a parish register would run from each person to all relatives, because every claim about descent could contradict another one.

For a [sum checked against a reference](specification.md#a-sum-checked-against-a-reference), selection and the first pass also follow the named relation and the identities of its targets. [Question::probes](../src/answer.rs) adds a count over these links for that search alone. The first pass collects contexts of amounts and links to find disjointness claims. Exact evaluation starts with the original membership conditions. It then checks the references independently of missing amounts, so an absent link cannot silently remove an entry.

From accepted interpretations the search goes on as follows.

- A name adds every claim that identifies it with another name or separates it from one. A unit left open adds these claims for all contexts, because it can stand for each of them. If two names turn out to belong to one thing, whatever was looked for under one is looked for under both.
- A statement adds the statements that contradict it, the claim that its property has one value, and what follows from it by accepted rules and might be contradicted elsewhere.
- An amount adds the claims that its unit has another name. A date adds the claims about its style. A pair of contexts adds the claim that they are disjoint.
- A member of an open choice is followed through every rule that can lead to a contradiction, because a contradiction anywhere can rule it out and thereby settle the choice.

Collecting too much costs time. Collecting too little gives a wrong answer. The first pass of the evaluation therefore still decides what matters, and it has to decide the same on the selection as on the whole collection. The search has a limit of steps that grows with the collection. Beyond it the search gives up and everything is evaluated.

Everything an answer rests on must have been accepted. An interpretation that turns out to matter although it was only looked at has not been followed any further, which is an error even if the answer happens to be right. Every build except a release build stops at it, and so do the tests.

### What a change of the evaluation requires

Independent reviews, recorded in the [journal](journal.md), found answers that differed between the selection and the whole collection. Most of these cases have one form. An open choice is settled by a contradiction, and the contradiction rests on a second name of a thing, a unit or a context that the question does not mention. Such a case is easily overlooked, because every single step of the search looks complete.

A new form of claim or condition, or a change in [evaluate.rs](../src/evaluate.rs), is therefore finished when

1. the search in `src/select` follows everything the new form can meet or contradict, also under other names,
2. the generator of random collections produces the new form together with open choices, identities and unrelated content,
3. a planted fault that leaves the new part of the search out is noticed.

### What is known and what may differ

Whether a name, a context or an agent is known is decided by the complete index and never by the selection.

The selection can answer a question for which the evaluation of the whole collection would exceed its limits. The owner agreed to this. The reverse is an error. When both evaluations answer, the [comparison](../tests/selection.rs) requires equal findings, grounds, conflicts, gaps, relevant interpretations and the steps by which the first pass reached them.

The [first pass](../src/answer.rs) keeps at most 32 explicit paths per conclusion or dispute. If a dispute shares a premise with the question and none of its visible paths suffices, an omitted path might still suffice. Once visible paths and choices stop adding interpretations, the [evaluator](../src/evaluate.rs) repeats the search over the same inputs for all such disputes together. For each interpretation it checks whether the current scope contains the interpretation and its premises. A conjunction requires both paths. An alternative requires one. Background evidence leaves this test unchanged. The result participates in the rule fixed point. If the scope grows, the search resumes. The additional lookups count towards search effort.

During replay [Reasons](../src/evaluate.rs) distinguishes three cases. All paths are covered, no path is covered, or one covered path is retained separately. The last case preserves a specific reason even if the display limit omits it. Only existence of a covered path affects convergence. At each expansion the search records the trigger and the newly reached IDs. Choices with the same effective members share one group. The [report](notation.md#why-a-dispute-matters-to-the-question) resolves its declarations under the current view, including after reuse of an exact answer.

An aggregate can still widen the scope. Suppose R asserts a statement and defines a rule that sums purchases. U supplies one purchase at price 1. A third interpretation denies that the total is 1. Asking about the statement in R also brings in the disputed sum. The first pass treats the contributors as background. The exact evaluation uses U and finds the contradiction. With U omitted there is no sum and the statement stands. The [boundary tests](../tests/disputes.rs) check the effect of shortening paths. They cannot establish that the scope of every aggregate matches the historian's intention.

For a count the first pass retains the union of possible contexts to find constraints. It also checks the scope before counting so a question that names one context can reach the rule. In exact evaluation the [count](../src/evaluate.rs) groups proofs by identified item, or by failed binding when exclusion establishes zero. It combines one scope per group, dropping incompatible unions and unions covered by a more general one. The work limit applies during this search. If no joint scope is possible, the result records a gap. A claim of completeness can independently establish zero.

A rule can use the lower bound of a range to test another statement. If the range is 3 to 4, the test can admit 3. A later rule that fixes the value at 4 invalidates that match. When a conflict uses a calculated filter, the [evaluator](../src/evaluate.rs) lets the current rule level settle. A conflict present before that level can already stop evaluation. This matters for reciprocal date constraints that could otherwise keep deriving incompatible bounds.

For a rule that looks up a fixed subject, each input row must scan at least the subject's own indexed facts for the requested property and polarity. Check that lower bound before building the join. Reject only if the existing step limit would be exceeded. A scan that exactly fits the remaining allowance must run. Further work, including any aliases, still counts.

A trial removal can change a range or resolve an ambiguous date. The [reduction](../src/answer.rs) retains the original disjointness constraints. Compare each application in the proposed proof with those in the original conflict. The same claim position may bind a different subject. A wider trial range suffices when it covers the original bindings and conclusion for the same rule, subject, scope and certainty. The calculation then belongs to the sufficient subset. For other applications, check the actual bindings and conclusion against the original model. Unrelated bindings of that rule have no effect.

The result can still include more grounds than necessary. An immediate contradiction can stop the original evaluation before it derives an intermediate fact needed by another proof. When that proof needs a chain through the missing fact, the check retains the longer explanation.

Units recorded exactly are an exception to the unknown numbers, for the reason given in [ADR-04](specification.md#adr-04-a-recorded-unit-survives-the-first-pass).

The [search](../src/select/conditions.rs) treats calculated values as unknown. It follows both operands and the [calendar and year boundary](../src/select/names.rs) needed by a date. In exact evaluation an identical pair of [arithmetic operands](notation.md#conditions) can describe one choice. The test compares expressions before using their ranges. A repeated variable or arithmetic on the same bindings and point constants qualifies. A range literal or a new choice in each operand can yield two values. The interval constructor `span` uses the outer bounds.

If a rule supplies a calendar or year boundary, the [evaluator](../src/evaluate.rs) first settles the rules for those properties and their transitive prerequisites. The remaining rules can then use the resulting dates. Otherwise a provisional calendar could settle a conflict or leave an invalid proof beside an independent one. This ordering gives no separate phase to a rule that itself helps determine the calendar on which it depends.

## Changes

An [open session](notation.md#keep-questions-open) owns the locked file. Each question keeps its perspective, exclusions, requester and answer or refusal in memory. The [session](../src/session.rs) updates these only after a confirmed commit. An earlier state can be reconstructed from the log.

1. Validate each question again. A new name may resolve a refusal. Check the calendar lookups that can suppress gaps outside the selected readings.
2. The [selection](../src/select.rs) remembers statement lookups, including empty ones, the usable and excluded readings and contested premises. Compare ordinary additions and decisions against these dependencies. Changes such as a new rule, identity, denial or context can require a wider search. A fallback to the whole collection repeats selection on each commit.
3. If the selected inputs are unchanged, reuse the answer and update search effort. For a variable unit, a new context can change the first pass. Even if that pass widens the search, reuse the exact result when the relevant records, ordered choices, reported statements and calendar checks still agree. Record contents are immutable.
4. Compare the updated answer by findings, grounds and [witnesses](notation.md#follow-a-derivation) per combination, conflicts, gaps, relevant interpretations and refusals. Enumeration order alone is immaterial. The [limits on grounds](#what-is-known-and-what-may-differ) still apply. On request, rebuild the evidence with current decisions and attribution. This can look up candidates again.

The session checks every registered question. It can repeat a search or an evaluation that ultimately leaves the answer unchanged. The [tests](testing.md#prototype-acceptance) distinguish these costs. M8 examines the cost of reopening and rebuilding indexes.

A [checkpoint](notation.md#resume-questions-after-closing-the-database) saves definitions outside the database. Version 1 checks the ordered history through the saved revision using CRC-64/XZ over the native text export. A second checksum covers the version, revision, history checksum and question definitions. A copy with the same history can resume the same questions. An empty history has no distinguishing records. The checks address accidental damage. A caller can construct a valid checkpoint and must have permission to query the database.

Restoration computes each initial answer at the saved revision, then passes every later commit through the same dependency checks as a live update. All registrations stay local until the whole request succeeds. The last update uses the current state of the store. A long history can require an intermediate state alongside it, and checking the history materialises its text export. The event lists describe the intervening updates. They exclude the work of rebuilding the baseline.

## All readings in one pass

The present evaluation computes everything anew for each combination of the open alternatives that matter for the question. Every independent choice between two readings doubles the work, even if the choices have nothing to do with each other.

Each conclusion can instead carry the readings under which it holds. De Kleer (1986) describes this for assumptions, and Benjelloun et al. (2006) for alternatives in a database that exclude each other. The engine would then derive a conclusion once, together with its minimal grounds, and drop grounds that contain two alternatives of one choice or a known contradiction. Withdrawing an interpretation would remove the grounds that contain it, and a conclusion without grounds would fall. This is our transfer of the two works to disputable rules and identities. No source shows that it works for them.

The idea applies only where a conclusion, once reached, stays valid when more is known. This does not hold for the following cases, which keep the evaluation by combinations.

- Counts, sums and denials from complete records.
- Ranges of a single-valued property that narrow each other. A conclusion from the wider range can fall when the narrower one is added.
- Dates whose style is described by more than one claim.
- Findings that are only possible, because a certain one can remove them.

A contradiction excludes a combination as a whole, also for conclusions that do not rest on it. The one pass therefore has to remove excluded combinations from every finding and not only from the grounds that contain the contradiction.

A further limit is the number of grounds. With recursive rules the number of minimal grounds of one conclusion can grow exponentially (Thapa and Staab 2026), so an upper limit remains, and an answer has to say when it was reached. The [reading note](../research-artefacts/reading-notes/database-techniques.md) states what each work shows.

## Checks

Each promise gets its check before the code that keeps it. [Testing](testing.md#prototype-acceptance) describes the checks of what is built and what they cannot show. The parts still to be built are checked as follows.

| Part | Promise | Check |
|---|---|---|
| Changes | A kept answer equals a new one, and an unaffected one is not computed again | Comparison after every step of random sequences of changes, with counters |
| One pass | The answer equals that of the evaluation by combinations, including excluded combinations | Comparison on random collections, and constructed cases with known answers beyond the limit of the reference |

## Points at which the design is given up

- If a typical question on a realistic collection still selects more than a third of all interpretations, selection by thing and property is not worth its effort. The evaluation itself then has to compute on demand.
- If equal answers can be reached only through exceptions for single cases, the selection is wrong in principle.
- If the grounds in the one pass grow beyond the limit for ordinary cases of the catalogue, the evaluation by combinations stays.

The share of a third is a proposal and has no empirical basis yet. Before M6 the owner agrees to the questions that count as typical, so that the result cannot be explained away afterwards.

## Known difficulty

The present evaluation can name different grounds for the same answer, depending on the order in which facts are found. If one claim states an age of 12 to 20 and another narrows it to 12 to 15, the conclusion that the person is of age rests on the first claim alone. If the narrower range is recorded directly, all claims are named, and if it follows from a rule, only the first one. Both answers are right, and the longer one names more than is needed. The selection keeps this behaviour, so that answers can be compared. The evaluation in one pass has to define the grounds independently of the order.

## Alternatives considered

- A storage library such as SQLite, redb or LMDB would supply writing and recovery and leave the parts specific to historical information to us. The owner decided against it because of the aim of the research, as [ADR-02](specification.md#adr-02-a-native-engine-instead-of-an-existing-database) records.
- Pages that are changed in place need a second log for recovery, although our records never change.
- A store of triples would split an interpretation into parts, although its claims stand and fall together.
- Storing conclusions beside the records would fix something that depends on the view and the revision.
