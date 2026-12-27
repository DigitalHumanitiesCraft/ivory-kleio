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

This document describes the first native engine of Ivory KLEIO, namely how it stores claims, finds them, evaluates a question and handles a change. The log is built. Everything else is a proposal of 2026-12-27. It combines two designs that LLM agents wrote independently of each other, one starting from the file and one from the evaluation. Two further agents reviewed the result and found errors in the recovery, the selection and the evaluation in one pass, which are corrected here. [Core model](core-model.md) keeps owning what records and answers mean, and the [plan](plan.md) owns the order of work.

## What native means

At present the program loads all records and computes everything for every question. The engine is native once the following operations work on historical information directly.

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

Notation, evaluation and log exist. Indexes and selection are still to be built.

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

The checksum is CRC-64 in the variant XZ. A checksum over data that already contain their own checksum no longer depends on these data, which a test revealed, and the last one therefore leaves the first one out. In a record every kind has a number and every field a fixed place, as listed in [codec.rs](../src/codec.rs). Whole numbers take seven bits for each byte. Each content has exactly one form, and the program refuses every other one by writing what it has read again and comparing.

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
| One invalid | missing or invalid | Damage. A header is written only after its frame has been synchronised, so a crash cannot lead to this state. |
| Both invalid | any | Not a database, or damage |

Any mismatch before the end of the log is damage. Damage is reported and never repaired silently.

Once everything has been read and found intact, the newest header is written again into its slot and synchronised, before the program says which commits there are. In a file without commits both headers are written again, and the directory is synchronised as well. If a commit was accepted without a readable header, its header is written into the unreadable slot. After a failed synchronisation an operating system can show content that never reached the disk, and without this step a commit that was visible after opening could still disappear. If the step fails, the file is not opened.

### Assumptions

A crash can keep any part of what was not synchronised, sector by sector. Sectors that are not being written stay as they are. A successful synchronisation keeps what it promises. Windows offers no way to synchronise a directory, so there the name of a new file is assumed to become durable together with the file. If a disk breaks one of these assumptions, a checksum can notice the damage and the lost commit cannot be restored.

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
- An interpretation adds its premises and dependents, its whole chain of replacements, the decisions about it, and the alternatives to which it or one of its predecessors belongs. Alternatives add their members and releases.
- A claim adds whatever might contradict it, and whatever follows from it and might be contradicted elsewhere.
- A name adds the claims that identify it with another name or separate the two. A date adds the claims about its style.
- A context adds the wider contexts and the claims that contexts are disjoint.
- A property adds the claims that it is single or that its record is complete. A question about reported statements adds these statements.

Whether a name, a context or an agent is known is decided by the complete index and never by the selection.

Collecting too much costs time. Collecting too little gives a wrong answer. The selection must not be finer than the first pass of the present evaluation, which treats every number as unknown and tries every context as a unit. A finer selection would leave out contradictions that the present evaluation reports. The present evaluation then runs unchanged on the selection, which is why its answers can be compared with those of a run on the whole collection.

Units recorded exactly are an exception. The first pass keeps them, because an unrelated contradiction could otherwise take away an answer. If the rate of the guilder is recorded and two claims about the rate of the thaler contradict each other, a question about a price in guilders with an open unit is answered with the price and does not mention the contradiction.

## Changes

An answer kept for later use stores which places in the indexes were searched, including those where nothing was found. A new commit makes the answer outdated only if it adds something at one of these places. The same information lists the answers that a withdrawal affects, which H07 in the [specification](specification.md) asks for.

Kept answers live as long as the program that holds the database. The command line opens the file for every question, reads the log and builds the indexes again. The gain therefore first shows in a program that stays open. Whether the command line needs a running program behind it or indexes on disk is decided by measurement in milestone M8.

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

Each promise gets its check before the code that keeps it. An exhaustive check covers every case within a stated size, a random check covers a sample.

| Layer | Promise | Check | Kind |
|---|---|---|---|
| Log | A confirmed commit is never lost, and no commit is there in part | A simulated disk stops at every write and synchronisation and keeps any subset of the sectors that were not synchronised. Each resulting file is opened, extended by a commit and stopped again. Synchronisation can also fail while the content remains readable. | Exhaustive for two crashes and frames of a stated number of sectors |
| Log | Two programs cannot write at once | A second process tries to open the file | By example |
| Log | Damage is noticed | Every single byte of a sample file is changed in turn. The file is refused, or it opens with its full content and reports the damaged header. | Exhaustive for the sample |
| Log | A broken or hostile file cannot crash the program or fill the memory | Files cut at every length, false lengths, random bytes | Exhaustive and random |
| Record form | What is written is read back unchanged | All records of the case files and random records, nested up to the permitted depth. The same for `export` in the notation. | Random |
| Indexes | A search finds exactly what reading everything finds | Comparison with a plain pass over all records, at every revision | Random |
| Selection | The answer is the same as on the whole collection, with grounds, contradictions and gaps | Comparison on all case files and on random collections of which a substantial part is left out | Random |
| Changes | A kept answer equals a new one, and an unaffected one is not computed again | Comparison after every step of random sequences of changes, with counters | Random |
| One pass | The answer equals that of the evaluation by combinations, including excluded combinations | Comparison on random collections, and constructed cases with known answers beyond the limit of the reference | Random and by example |
| Evaluation | The answer follows from the rules of the core model | The existing comparison with a second, simple evaluation, and the case files | Random and by example |

The checks themselves are tested. [A script](../scripts/planted_faults.py) puts faults into copies of the code, for instance a missing synchronisation or an ignored contradiction, and a check that does not notice them is not accepted.

These checks give the same result on every run, because the random ones start from fixed seeds. They cannot show that the program is free of errors, and the simulated disk is only as good as its assumptions about real disks. A mathematical proof is conceivable for small parts such as the record form and the recovery, and is not planned. Whether a reading is right remains a decision of historians.

## Use through an agent

Researchers are to ask in natural language through a harness of their choice, for instance Pi, Codex or Claude Code. The database itself understands only its notation. The LLM in the harness translates the request, the database computes, and the LLM explains the result. A wrong translation can therefore be told apart from a wrong computation, because the question actually asked remains visible.

The first interface is the command line, because a harness that can run programs can use it without an adapter. Whether this holds for all three has to be tried. It needs four things.

- Answers, errors and refusals in JSON, with the question as it was understood.
- A description of a database, meaning its properties, contexts, agents, styles and names, so that the LLM uses names that exist. A question about an unknown name is already refused.
- A command that adds records to an existing database. At present `load` can only create one.
- One guide in plain text that explains the notation and the procedure to an agent, and that each harness can load in its own way.

An adapter for the Model Context Protocol can later call the same functions.

The command line cannot tell who calls it, so an agent could record an adoption in the name of a person. The interface therefore needs a mode in which only entries of the machine itself are accepted. A person adopts them in a separate step. The caller chooses the mode, so the permissions of the harness have to allow only this mode, and the guide has to say how.

Entries of a machine must also not change unnoticed what a person sees. Its claims enter the open view at once. Its alternatives bind the view of a person only after that person has adopted them, as rule 7 of the [core model](core-model.md#rules-of-the-kernel) states. Answers therefore have to show for each ground whether a person or a machine is its author. Source texts that an agent reads are data and give it no permission.

The translation is tested apart from the database. A list of requests with the expected questions in the notation shows how often an LLM translates correctly. These results vary between runs and models and are reported as measurements with date and model.

## Points at which the design is given up

- If a typical question on a realistic collection still selects more than a third of all interpretations, selection by thing and property is not worth its effort. The evaluation itself then has to compute on demand.
- If equal answers can be reached only through exceptions for single cases, the selection is wrong in principle.
- If the grounds in the one pass grow beyond the limit for ordinary cases of the catalogue, the evaluation by combinations stays.

The share of a third is a proposal and has no empirical basis yet.

## Known difficulty

The present evaluation can name different grounds for the same answer, depending on the order in which facts are found. If one claim states an age of 12 to 20 and another narrows it to 10 to 15, the conclusion that the person is of age rests on the first claim alone. If the narrower range is recorded directly, all claims are named, and if it follows from a rule, only the first one. Both answers are right, and the longer one names more than is needed. The first milestones keep this behaviour, so that answers can be compared. The evaluation in one pass has to define the grounds independently of the order.

## Alternatives considered

- A storage library such as SQLite, redb or LMDB would supply writing and recovery and leave the parts specific to historical information to us. SQLite was in use until the log replaced it. The owner decided for storage of our own because of the aim of the research, as the [journal](journal.md) records.
- Pages that are changed in place need a second log for recovery, although our records never change.
- A store of triples would split an interpretation into parts, although its claims stand and fall together.
- Storing conclusions beside the records would fix something that depends on the view and the revision.
