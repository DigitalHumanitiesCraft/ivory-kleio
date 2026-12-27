# The same cases in an ordinary SQL database

An own database kernel is only worth the effort if an existing database cannot do the same with reasonable means. To find out, ten cases of the [catalogue](../cases/catalogue/README.md) were implemented in SQLite. An LLM agent wrote schema, records and queries on 2026-12-27 without access to the Rust prototype, and wrote down the expected answers from the case descriptions before the schema existed. The cases are texts 2 and 6, places 3 and 6, events 1 and 2, quantities 1 and 3, and theory 4 and 5.

## Result

The SQL database gives the expected values for every question of the ten cases. Most queries would also serve other cases of the kind. Five questions need logic written for the case.

| Question | What is written for the case |
|---|---|
| Texts 6, questions 3 and 4 | The rule about when two sources are independent is entered by hand for one pair |
| Places 6, question 5 | The query contains the criterion for a new building |
| Quantities 3, question 1 and the dating in question 5 | The query repeats a scholar's rule for the date of the charter |

This works because `schema.sql` contains a general evaluation written in SQL. Nearly half of the file consists of views and triggers that combine the alternatives, trace grounds, narrow ranges and find contradictions. Records and ordinary joins alone would leave this work to every query.

One extension was tried with places 3. A third reading of the mile and a doubt about the length of a rod were added as rows, and no query had to change.

## What follows for the prototype

The historical information in these cases can be represented and questioned in a relational database. What such a database lacks is the evaluation, and both implementations had to build one. The comparison therefore supports the evaluation of claims, alternatives and grounds as the actual contribution of the prototype. It gives no reason for a storage engine of its own, and an existing database could take over storage, transactions and indexes.

Three differences remain between the two evaluations.

- In the prototype a scholar's rule is a claim that can be disputed, replaced or set aside. The SQL version has general rules for chains, inverses, sums and distances. Any other rule becomes part of a query, as in the table above, and then lies outside what can be disputed.
- The prototype names every separate set of interpretations that leads to a finding, up to a limit. For collections without numbers, tests check that each set suffices and contains nothing superfluous. Counts and sums name only one way to what they include. The SQL version returns correct values, but its reasons for excluding a combination can be incomplete or contain more than needed.
- A question in the notation of the prototype states only its conditions. In SQL every query also has to join the possible combinations and pass on the grounds it used.

Both evaluations examine every combination of open alternatives, so their effort doubles with each further choice between two readings. Neither has been tried with a large collection.

The comparison has limits. Schema and prototype were each written by an LLM, the author of the schema knew the ten cases, and a database specialist might find a shorter solution. PostgreSQL and extensions such as ProvSQL have not been tried.

## Imprecise places in the case descriptions

- Quantities 1 calls twelve pounds the total "without deductions or other income". Taken literally, this contradicts the answer to question 5.
- Texts 6, question 1 needs the assumption that a list with a term ending in 1107 was written in 1107 or later.
- Places 6, question 1 names three senses of "the same" and answers for two.
- Events 1 bases an interpretation on the identity of the sale although one source alone supports it.
- Events 2 does not say when summer begins and ends.

## Running it

```sh
python run.py
python run.py --show P3.1
python run.py --extend
python probe.py
```

Python 3.11 or later with its bundled SQLite is enough. `run.py` loads the records, runs the queries and compares. Two comparisons of places 6 report an additional row, which is the third sense of "the same" listed above. The codes T, P, E, N and H stand for texts, places, events, quantities and theory.
