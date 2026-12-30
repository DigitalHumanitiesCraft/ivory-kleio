---
title: Agent interface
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
related: [specification, core-model, notation, engine-architecture, architecture, testing, plan]
---

# Agent interface

This document states how researchers are to use the database in natural language through an agent harness of their choice, and what the program needs for it. It is the basis for milestone M5 of the [plan](plan.md), which the owner has not yet agreed to. The owner asked for the independence from a single harness on 2026-12-27 and named Pi, Codex and Claude Code as examples. Everything else here is a proposal of an agent.

## Division of work

```
 researcher          asks, checks how the question was understood, decides
     |
 LLM in a harness    translates into the notation, explains the answer
     |
 command line        reads a question or records, writes text or JSON
     |
 database            computes, refuses what it does not know, records who said what
```

The database understands only its [notation](notation.md). A wrong translation can therefore be told apart from a wrong computation, because the question actually asked remains visible. No LLM takes part in the computation.

## What exists

An agent that can run programs can already use the [command line](notation.md). It can check a file with records, create a database from it, ask, and trace an answer back to the wording of a source. A question that names something no record mentions is refused with that name, so an invented property does not lead to an empty answer. `claims` does not do this and gives an empty list. The program ends with 0 if all went well, with 1 if a checked file gives other answers than expected, and with 2 if it refuses or fails.

The [native commands](notation.md#inspect-and-revise-a-result) expose occurrences, question reports and revision differences. A single commit can be appended at an expected revision. An [open session](notation.md#keep-questions-open) can track named questions across such commits. A requester can be named separately from the perspective used. The program accepts this attribution on the caller's word. Direct session access permits writes and has no protection against impersonation.

The following is missing or gets in the way.

- JSON covers questions and their refusals. Several administrative commands and file errors still give text only.
- `claims` without a name lists all statements, but nothing lists the contexts, agents and rules of a database. An agent has to read the whole `export` for them.
- `why` explains interpretations and not choices.
- While one program has a database open, a second one is refused, even for reading.
- Nothing prevents an agent from recording a decision in the name of a person.

## Example

A historian asks in German whether the inn can have burned in 1705. The LLM asks the database of the [stories file](../cases/stories.ivory).

```
request    Kann das Wirtshaus 1705 gebrannt haben?
question   whether inn burned 1705
answer     always: possibly
             possibly because Inn
why Inn    Inn by Reader A, 2026-12-27: A span is named
             from Town book of Merzhofen, entry 2: "burned between 1700 and 1710"
reply      Ja, das ist möglich. Nach Reader A nennt Eintrag 2 die Spanne 1700 bis 1710.
           Gefragt wurde, ob "inn" im Jahr 1705 "burned".
```

The reply names the question actually asked, the reading, its author and the wording of the source.

## Requirements

| ID | Behavior | Met when |
|---|---|---|
| AI-01 | Every command can give its result as JSON, including refusals. | For every question of the case files, the text answer can be built from the JSON alone. For every other command and every refusal, a test compares the JSON of one example with a written expectation. |
| AI-02 | A command describes a database. It lists properties, contexts, agents, styles, rules and single-valued or complete properties, and finds names by a part of them. | For every case file, the description and its search find every name in its questions that the records contain. |
| AI-03 | A command adds records to an existing database as one commit, or refuses all of them with the place of the first error. | After a refusal, `export` gives the same as before. |
| AI-04 | In the mode for machines the caller names the machine it writes for. The table below says what is accepted. | Each row of the table has a test that is accepted and one that is refused. For each harness tried, the guide shows how to permit only this mode. |
| AI-05 | An answer shows for each interpretation it names whether a person or a machine is its author. | A test finds this in text and JSON for an answer that rests on both. |
| AI-06 | One guide in plain text explains notation and procedure to an agent. | Two harnesses put the same requests to the same database, one after the other, without a change to the program. The share of right questions is reported for each. |
| AI-07 | A proposal of a machine is kept with its invocation, meaning the LLM, the harness and the request. | `why` shows the invocation of a proposal. |

AI-01 to AI-03 serve [US-08](specification.md#us-08-a-question-in-ones-own-words), AI-04, AI-05 and AI-07 serve [US-06](specification.md#us-06-a-proposed-interpretation-examined-and-changed). `Store::commit` already adds all records or none, so AI-03 only needs a command.

### What the mode for machines accepts

Some records have no author, so the mode cannot judge them by one.

| Record | Accepted |
|---|---|
| Interpretation, alternatives | If the named machine is the author |
| Withdrawal, release | If the named machine is the one who withdraws or releases. The [rules of the kernel](core-model.md#rules-of-the-kernel) then limit them to its own records. |
| Adoption, rejection | Never |
| Source, trace, reported statement, context | Yes. They say what a source contains and belong to no view. The commit names the machine. |
| Agent | Only the machine itself |

The command line cannot tell who calls it. The caller chooses the mode, so the protection depends on the permissions of the harness. It guards against mistakes of an agent and not against someone who wants to deceive.

Claims of a machine enter the open view at once and can therefore change what everyone sees there. Its alternatives bind the view of a person only after adoption. Source texts that an agent reads are data and give it no permission.

### Form of the JSON

| Object | Content |
|---|---|
| Answer | version of the form, revision, view, the question as it was read, outcomes, contradictions, gaps, and the kind of author of every interpretation named |
| Outcome | the alternatives under which it holds, and its findings |
| Finding | values, one of certain, possible or denied, and every set of grounds |
| Gap | its kind, the names and interpretations concerned, and the text shown to people |
| Refusal | its kind, the name or place concerned, and the text shown to people |

A gap belongs to an answer and ends with 0. A refusal replaces the answer and ends with 2. The kinds follow `Gap` and `Refusal` in the code.

### Names and places

The commands are to be called `describe` and `add`, the options `--json` and `--machine NAME`. The guide is to lie in `guide/` beside the program and the list of requests in `cases/requests/`, because both are tested with it.

## What the guide has to teach

Working with invented records showed where a plausible entry or question leads to an answer that is right and still surprising. An LLM will presumably make the same mistakes, which the list of requests is to find out.

| If someone writes | the answer | What is missing |
|---|---|---|
| that a fire was in 1700 or 1710, and asks for 1705 | is "nothing" | the claim that a fire has one date (`single`) |
| five payments, and asks for their sum | is "nothing", with the gap that two names might mean one payment | the claim that they are different (`distinct`) |
| entries in several units, and asks for amounts in one | leaves the others out without saying so | a second question for the amounts without a unit, or a rate |
| that no entry was found, and asks how many there are | is "nothing" and not zero | the claim that the record is `complete` |
| a date without calendar and beginning of the year | names the unknown style as a gap | the two claims about the style |

The [core model](core-model.md#rules-of-the-kernel) states the rules behind this, above all rules 8 to 11. The guide should also say that "nothing" speaks about the database and not about the past, and that a contradiction is a result to be reported and not an error to be repaired.

## Evaluation

The translation is tested apart from the database. A list of requests in German and English with the expected questions in the notation shows how often an LLM translates correctly. Such results vary between runs and models. They are reported as measurements with date and model and never serve as expected values of a test. [Research methodology](research-methodology.md#comparative-evaluation) states what an evaluation with researchers has to examine.

The number of requests and the share of right translations that counts as sufficient are fixed before the first measurement.

## Open decisions

| Question | Proposal |
|---|---|
| Is the command line the first interface, or an adapter for the Model Context Protocol? | The command line, because a harness that can run programs needs nothing else for it. Whether this holds for all three is tried in M5. An adapter can later call the same functions. |
| Is the invocation of AI-07 recorded as claims about the interpretation or as a record of its own? | As a field of the commit, so that sources and traces entered by a machine have it too. This needs a new version of the file. |
| May several programs read a database at the same time? | Not in M5. The lock would have to distinguish reading from writing, and an agent asks one question after the other. |
