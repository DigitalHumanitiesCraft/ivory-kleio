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
updated: 2026-12-27
related: [plan, core-model, notation, architecture, testing, specification]
---

# Engine architecture

This document describes the first native engine of Ivory KLEIO, namely how it stores claims, finds them, evaluates a question and handles a change. It is a proposal of 2026-12-27, and none of it has been built. It combines two designs that LLM agents wrote independently of each other, one starting from the file and one from the evaluation. Their statements about the present code were checked in the code where the design depends on them. [Core model](core-model.md) keeps owning what records and answers mean, and the [plan](plan.md) owns the order of work.

## What native means

Today each record is a piece of text to SQLite, and the program loads all of them and computes everything for every question. The engine is native once the following operations work on historical information directly.

| Operation | What the engine has to know |
|---|---|
| Store | A claim with its source, author, grounds and premises is the unit that is written, checked and read. |
| Find | Claims are found by thing, property, value, uncertain range and context. |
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
 | Command line            text for people, JSON for programs   |
 | Notation                questions and records                |
 | Evaluation              readings, grounds, contradictions    |
 | Selection               which records can affect a question  |
 | Indexes                 can be rebuilt from the log          |
 | Log                     the only place where records live    |
 +--------------------------------------------------------------+
```

Notation and evaluation exist. Log, indexes and selection are new. SQLite is removed as soon as the log passes its checks.

## Log

Records never change and refer only to earlier ones, so a file to which entries are only added fits them. The position of a record orders premises before what rests on them, and an earlier revision is the part of the log up to a position.

| Part of the file | Content |
|---|---|
| Two headers | Format and version, last revision, end of the log, checksum. They are written in turn, so that the previous one survives a crash. |
| One frame per commit | Length, revision, note, new names, records, checksum over the content and over the preceding frame |

Records are written in a compact form of our own. Names and properties are defined once and then referred to by number.

A commit is checked first. Then its frame is written and synchronised, then the header. Only then is it confirmed. If synchronising fails, the program refuses further writes until the file is opened again.

On opening, the newest valid header names the last confirmed commit. A complete frame after it is accepted. An incomplete frame after it is the trace of a crash and is ignored. Anything else that does not match its checksum is reported as damage and never repaired silently. Opening changes nothing in the file.

A checksum notices accidental damage. Someone who changes a file on purpose can also calculate a new checksum, so protection against forgery would need signatures and is outside the first engine.

## Indexes

All indexes are derived from the log. They live in memory first. Deleting them loses no information.

| Index | Finds | By |
|---|---|---|
| `names` | the number of a name and its first mention | text |
| `about` | claims and denials | property and subject |
| `value` | subjects | property and value |
| `range` | uncertain numbers and dates | property, unit or style, bounds |
| `context` | claims limited to a context | context |
| `rests` | everything that uses a record as premise, trace, member, predecessor or object of a decision | record |
| `rules` | rules that use or conclude a property, and claims that it is single or complete | property |
| `apart` | claims that names or contexts differ | name or context |

`range` serves the search for claims only. A question must not leave out a claim because its number lies outside the range asked for, since that claim can contradict a reading and thereby exclude it. Dates are indexed by the year as written, because the day depends on a calendar that is itself a disputable claim.

## Selection

Before evaluation the engine collects every record that can affect the question. It starts from the things and properties in the question and repeats the following steps until nothing is added.

- A rule that can conclude something needed adds its conditions.
- An interpretation adds its premises, its replacements, the decisions about it and the alternatives it belongs to.
- A claim adds whatever might contradict it, and whatever follows from it and might be contradicted elsewhere.
- A name adds the claims that identify it with another name or separate the two. A date adds the claims about its style.

Collecting too much costs time. Collecting too little gives a wrong answer. The present evaluation then runs unchanged on the selection, which is why its answers can be compared with those of a run on the whole collection.

## Changes

An answer kept for later use stores which places in the indexes were searched, including those where nothing was found. A new commit makes the answer outdated only if it adds something at one of these places. The same information lists the answers that a withdrawal affects, which H07 in the [specification](specification.md) asks for.

## All readings in one pass

The present evaluation computes everything anew for each combination of open alternatives. Every independent choice between two readings doubles the work, although most choices have nothing to do with each other.

Each conclusion can instead carry the readings under which it holds. De Kleer (1986) describes this for assumptions, and Benjelloun et al. (2006) for alternatives in a database that exclude each other. The engine would then derive a conclusion once, together with its minimal grounds, and drop grounds that contain two alternatives of one choice or a known contradiction. Withdrawing an interpretation would remove the grounds that contain it, and a conclusion without grounds would fall. This is our transfer of the two works to disputable rules and identities. No source shows that it works for them.

Two limits are known. With recursive rules the number of minimal grounds of one conclusion can grow exponentially (Thapa and Staab 2026), so an upper limit remains, and an answer has to say when it was reached. Counts, sums and denials from complete records are not covered by the works read. Questions that need them keep the present evaluation. The [reading note](../research-artefacts/reading-notes/database-techniques.md) states what each work shows.

## Checks

Each promise gets its check before the code that keeps it. An exhaustive check covers every case within a stated size, a random check covers a sample.

| Layer | Promise | Check | Kind |
|---|---|---|---|
| Log | A confirmed commit is never lost, and no commit is there in part | A simulated disk stops at every write and synchronisation of a sequence of commits, and keeps any part of what was not synchronised. Every resulting file is opened. | Exhaustive for short sequences |
| Log | Damage is noticed | Every single byte of a sample file is changed in turn. The file is refused, or it opens with its full content because the other header suffices. | Exhaustive for the sample |
| Log | A broken or hostile file cannot crash the program or fill the memory | Files cut at every length, false lengths, random bytes | Exhaustive and random |
| Record form | What is written is read back unchanged | All records of the case files and random records, nested up to the permitted depth | Random |
| Indexes | A search finds exactly what reading everything finds | Comparison with a plain pass over all records, at every revision | Random |
| Selection | The answer is the same as on the whole collection, with grounds, contradictions and gaps | Comparison on all case files and random collections | Random |
| Changes | A kept answer equals a new one, and an unaffected one is not computed again | Comparison after every step of random sequences of changes, with counters | Random |
| One pass | The answer equals that of the evaluation by combinations | Comparison on random collections without counts and complete records | Random |
| Evaluation | The answer follows from the rules of the core model | The existing comparison with a second, simple evaluation, and the case files | Random and by example |

The checks themselves are tested. Faults are put into the code on purpose, for instance a missing synchronisation or an ignored contradiction, and a check that does not notice them is not accepted.

These checks give the same result on every run, because the random ones start from fixed seeds. They cannot show that the program is free of errors, and the simulated disk is only as good as its assumptions about real disks. A mathematical proof is conceivable for small parts such as the record form and the recovery, and is not planned. Whether a reading is right remains a decision of historians.

## Use through an agent

Researchers are to ask in natural language through a harness of their choice, for instance Pi, Codex or Claude Code. The database itself understands only its notation. The LLM in the harness translates the request, the database computes, and the LLM explains the result. A wrong translation can therefore be told apart from a wrong computation, because the question actually asked remains visible.

The first interface is the command line, because a harness that can run programs can use it without an adapter. Whether this holds for all three has to be tried. It needs four things.

- Answers, errors and refusals in JSON, with the question as it was understood.
- A description of a database, meaning its properties, contexts, agents, styles and names, so that the LLM uses names that exist. A question about an unknown name is already refused.
- A command that adds records to an existing database. At present `load` can only create one.
- One guide in plain text that explains the notation and the procedure to an agent, and that each harness can load in its own way.

An adapter for the Model Context Protocol can later call the same functions.

The command line cannot tell who calls it, so an agent could record an adoption in the name of a person. The interface therefore needs a mode in which only entries of the machine itself are accepted. A person adopts them in a separate step. Source texts that an agent reads are data and give it no permission.

The translation is tested apart from the database. A list of requests with the expected questions in the notation shows how often an LLM translates correctly. These results vary between runs and models and are reported as measurements with date and model.

## Points at which the design is given up

- If the log loses a confirmed commit in any simulated crash and the cause cannot be removed, SQLite stays.
- If a typical question on a realistic collection still selects more than a third of all interpretations, selection by thing and property is not worth its effort. The evaluation itself then has to compute on demand.
- If equal answers can be reached only through exceptions for single cases, the selection is wrong in principle.
- If the grounds in the one pass grow beyond the limit for ordinary cases of the catalogue, the evaluation by combinations stays.

The share of a third is a proposal and has no empirical basis yet.

## Known difficulty

The present evaluation can name different grounds for the same answer, depending on the order in which facts are found. If one claim states an age of 12 to 20 and another narrows it to 10 to 15, the conclusion that the person is of age rests on the first claim alone. If the narrower range is recorded directly, all claims are named, and if it follows from a rule, only the first one. Both answers are right, and the longer one names more than is needed. The first milestones keep this behaviour, so that answers can be compared. The evaluation in one pass has to define the grounds independently of the order.

## Alternatives considered

- A storage library such as SQLite, redb or LMDB would supply writing and recovery and leave the parts specific to historical information to us. It is in use until the log replaces it. The owner decided for storage of our own, because the unit that is stored and checked is to be the claim itself.
- Pages that are changed in place need a second log for recovery, although our records never change.
- A store of triples would split an interpretation into parts, although its claims stand and fall together.
- Storing conclusions beside the records would fix something that depends on the view and the revision.
