---
title: Notation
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
updated: 2026-12-27
related: [core-model, testing, architecture]
---

# Notation

Records and questions are written as plain text. A script such as [the dating of a fire](../cases/quantities-3-fire.ivory) holds the records of a case, its questions and the answers expected for them. `ivory check SCRIPT` stores the records in memory, asks the questions and compares. `ivory load SCRIPT DATABASE` creates a database file from the records, and `ivory ask DATABASE "find ..."` asks a single question, with `--at` at an earlier revision, with `--as` in the view of an agent, and with `--without` as if an interpretation did not exist. `ivory log DATABASE` lists the revisions. `ivory claims DATABASE --about NAME` finds statements, and also takes a property and a value. `ivory uses DATABASE RECORD` lists what rests on a record, and `ivory why DATABASE INTERPRETATION` on what an interpretation rests. `ivory export DATABASE` writes all records in this notation, and `ivory verify DATABASE` checks the file. With `--effort`, `ask` also shows how much was looked at. With `--everything` it evaluates the whole database without the [selection](engine-architecture.md#selection), which has to give the same answer and takes longer. What the records mean is defined in [the core model](core-model.md).

A line at the margin opens an entry. Indented lines belong to it. A line that ends in a comma, an opening bracket, `if` or `where` continues on the next line. `#` begins a comment.

## Entries

```
on 2026-12-27                                  # date of the interpretations that follow
agent A person "Editor A"                      # or: machine
context lb "pound of haller"                   # units, styles of dating, periods, standpoints in law
context legal_1641 "Law as seen from 1641" in law

source S1 synthetic "Sale charter, 1412"       # or: historical
  S1.a "line 1" wording "Ich Cunrat ..."       # a trace: id, place, wording or feature, content
  S1.b "seal" feature "Detached and reattached"
trace S0.c of S0 "f. 2r" wording "Item"        # a further trace of a source recorded earlier

claim R1 by A from S1.a, S1.b given R0 because "Same hand"
  sale seller Cunrat                           # all claims of one entry stand and fall together
  sale price 40 [lb]
claim W1 by A assumed because "General rule"   # neither traces nor premises
  ?x grandfather ?z if ?x father ?y, ?y father ?z
claim R2 by A from S1.a replaces R1 because "Read again"
  sale seller Konrad

choice C1 by A one of R3, R4 because "..."          # exactly one holds
choice C2 by A at most one of R5, R6 because "..."  # possibly none
release C1 by A because "..."
withdraw R4 by B because "..."                 # only by its author, or a person for a machine
adopt R3 by B because "..."                    # counts in the view of B, see `as`
adopt C3 by B because "..."                    # a choice of a machine binds B from now on
reject R3 by B because "..."

reported Q1 Haan burned barn                   # a statement that nobody vouches for
commit "before"                                # stores everything above as one revision
```

Every id is used once in a script, across all kinds of record. Ids and names begin with a letter and contain letters, digits, `_`, `-`, `.`, `/` and `'`. A word that has a meaning of its own at a place, such as `if` after a value or `single` at the beginning of a claim, cannot be used there as a name. Things of the past need no entry of their own.

In quoted text a backslash gives the next character another meaning. `\"` is a quotation mark, `\\` a backslash, `\n` a new line, `\t` a tab, `\r` a carriage return and `\u{E9}` the character with this number.

## Claims

| Form | Meaning |
|---|---|
| `subject property value` | The property has this value. |
| `not subject property value` | It does not have this value. |
| `... within law` | Limited to a context. It also applies in contexts that belong to it. |
| `statement if condition, condition` | A rule. If all conditions hold, so does the statement. |
| `single date` | The property has one value for each subject. Ranges stated for it narrow each other, and values that cannot be reconciled contradict each other. Two names do so only if someone says that they belong to two things. Any other value than the recorded one is denied. |
| `distinct a, b, c` | No two of these names belong to one thing. |
| `a is b` | Both names belong to one thing. What is stated of one is found for the other. This cannot be limited to a context. |
| `not a is b` | They belong to two things. |
| `complete ?x member dyers` | Everything that fits this pattern is recorded. What is not recorded is denied, and the denial rests on this claim. Without such a claim silence says nothing. The record is read by name, so whoever thinks that a listed name means the one asked for has to record that as a possibility. Nothing is denied while something recorded cannot be compared with it, such as a date of unknown style. |
| `disjoint y1431, y1440` | No two of these contexts overlap. Otherwise two contexts can always overlap, as a place and a period do, and statements limited to one of each are used together. |

## Values

| Form | Meaning |
|---|---|
| `Cunrat` | A thing |
| `"dono dedit"` | Text |
| `40`, `1/2`, `0.5` | A number |
| `40 [lb]` | An amount in a unit. The unit is a context. |
| `13..15`, `3150..`, `..60`, `..` | One number somewhere in the range. Two dots alone stand for any number. |
| `3 \| 5..7` | One number among these |
| `1412-10-16 @modern`, `1412-10 @modern`, `1412 @modern` | A date, as exact as the source gives it. The style is a context. |
| `1346..1346-02-20 @court` | One day somewhere between the beginning of the first and the end of the second date. A month in which the year begins lies in two parts. |
| `absent destroyed` | There is no value. Reasons are `destroyed`, `not_recorded`, `illegible`, `not_applicable` and `not_found`. Two missing values are not one value, and a missing value is not counted. Only a variable that a question asks for shows the reason. `not_applicable` contradicts any value. |

A style of dating is resolved through two claims about it, `modern calendar "julian"` (or `"gregorian"`) and `modern year_begins "01-01"`. A year is named after the 1 January that falls into it, or that precedes it if the year begins between January and August. Without both claims a date cannot be compared.

## Conditions

Conditions are evaluated from left to right, so a variable needs a value before it is compared or calculated with.

| Form | Meaning |
|---|---|
| `?x father ?y` | Finds everything stated or derived. Variables take any value. |
| `?x date 1412-10 @modern` | A range asks for any value in it. The answer is certain if everything the record allows lies in the range. |
| `not ?x father ?y` | Finds stated or derived denials. If the names are known, it also finds what is missing in a record claimed to be `complete`. |
| `?x price ?n [lb]` | Finds amounts in this unit and takes the bare number |
| `?x owner ?y within law` | Finds what applies in this context. Without `within`, everything is found, and the answer names the contexts to which it is limited. |
| `?a < ?b`, `<=`, `=`, `!=`, `>=`, `>` | Comparison. If it holds only for some of the possible numbers, the result is marked as possible, and the variable keeps only the numbers that remain. |
| `?n := ?a * ?b` | Names a calculated value |
| `?n := count ?x of (...)` | Number of different things found. It is a range if some names may belong to one thing. It is zero only if everything in question is denied or fails a comparison, or if the record is claimed to be `complete`. |
| `?n := sum ?x price of (...)` | Sum of a property over the different things found, with its unit. It gives nothing if a value is missing, if two names may belong to one thing, or if nothing is found, and the answer names the first two as a gap. `sum ?x price within law of (...)` takes the values that apply in a context. |

A variable can be given a value only once. Calculations use `+`, `-`, `*`, `/`, brackets and the following functions. The units `day` and `year` can be added to dates, for instance `?d + 2 [day]`. The difference of two dates is counted in `[day]`. A unit after a product counts the whole product. After a sum or difference it belongs to the last number, so `(?a - ?b) [lb]` needs its brackets. To convert units, multiply the bare numbers and give the new unit: `?x worth ?n * ?r [d] if ?x price ?n [lb], lb pence ?r`.

| Function | Meaning |
|---|---|
| `from(?a)` | Not earlier or smaller than `?a` |
| `until(?a)` | Not later or greater than `?a` |
| `span(?a, ?b)` | Somewhere between the two |
| `or(?a, ?b)` | One or the other |

A reported statement can be asked about through the properties `reports_subject`, `reports_property`, `reports_value` and `reports_denial` (`"yes"` or `"no"`) of its id. `Barbara said Q1` is then an ordinary claim about what was said.

## Questions

```
ask "1. Who bought the mill?" at "before" as A
  find ?who where sale buyer ?who
  -> R3: ?who = hospital because R1 R3
  -> R4: ?who = Ulrich
  -> contradiction: R2 R5
  -> gap: S3 and S4 might be one thing
```

`at` names the commit after which the question is asked. `as` asks in the view of an agent. This view contains what the agent adopted and nothing else. Own claims have to be adopted as well, because an author can put forward readings without deciding for one. `without R3, R4` asks what would follow if these interpretations had been withdrawn. Both can be left out. `whether` instead of `find ... where` asks if the conditions are met, and is answered with `yes`, `possibly`, `no` or `denied`.

Each expected line gives one outcome. Before the colon stand the picks under which it follows, joined with `+`, or `always` if no open choice matters. Several combinations with one outcome are joined with `or`. Picks that follow from others can be left out, as long as the line names all combinations of the outcome and no others. `neither R5 R6` means that no member of an open choice holds. After the colon stands what was found, with several findings separated by semicolons.

| Finding | Meaning |
|---|---|
| `?who = hospital` | Certain under these picks |
| `possibly ?who = hospital` | Depends on numbers or dates that are not known exactly |
| `not ?who = hospital` | Denied |
| `no`, `no ?a = ...` | Everything recorded that comes into question certainly fails one of the conditions. If something remains of which nothing is known, the answer is `nothing`. |
| `nothing` | The database has no answer. This says nothing about the past. |
| `... within law` | Limited to these contexts |

Numbers are shown as decimals where that is exact. Each finding names the interpretations it rests on, with alternatives joined by `or`. A count or sum names one way to everything that was counted, and which one can depend on the ids if several are equally short. The same holds for the context to which a count is limited, if it could be limited to one or another. If ranges narrow each other, the finding can name more of them than would be enough.

All outcomes must be listed. Lines with `contradiction:` and `gap:` and the reasons after `because` are compared where they are given. Reasons have to be one of the alternatives, complete and without additions. A question about a name that no record mentions is refused with `refused: no record mentions ...`.
