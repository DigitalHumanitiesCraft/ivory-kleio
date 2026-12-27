# Published techniques for the native engine

Recorded 2026-12-27. An LLM agent read the twelve works below for the question which published techniques the [native engine](../../knowledge/engine-architecture.md) can build on. A second pass compared the central statements on the works by de Kleer, Benjelloun et al., Sen et al., Maddox et al., Motik et al. and Thapa and Staab with their texts. No person has checked the reading, so the [corpus inventory](../corpus.csv) lists all of them as `partial`. Their measurements were not repeated.

## What the works show

| Work | Finding used here |
|---|---|
| de Kleer (1986), `dekleer-1986` | A program can keep for each conclusion the minimal consistent sets of assumptions under which it holds, and separately the minimal sets that contradict each other. It need not go through the combinations one by one. |
| Benjelloun et al. (2006), `benjelloun-2006` | Alternatives that exclude each other can be stored with the origin of every derived value and queried without listing every possible world. Whether one value can occur is decided in polynomial time, whether a whole table can occur is NP-hard (Theorem 4.12). |
| Green et al. (2007), `green-2007` | The grounds of a conclusion can be calculated along with it, also for recursive rules without negation. A plain list of contributing records loses which of them suffice together. |
| Sen et al. (2025), `sen-2025` | ProvSQL first kept the grounds in a table of PostgreSQL and moved them into files outside the database that are only extended. The authors report shorter running times for this version. Recursive queries and nested aggregates are not covered. |
| Maddox et al. (2016), `maddox-2016` | Versions of a table can share their records if bitmaps say which version contains which record. |
| Thapa and Staab (2026), `thapa-2026` | With recursive rules the number of minimal grounds of one conclusion can grow exponentially with the collection. For a fixed query without recursion it stays polynomial. |
| Hu et al. (2018), `hu-2018` | After a small change, conclusions can be corrected without computing everything again, also with negation. The method keeps no grounds. |
| Motik et al. (2015), `motik-2015` | The withdrawal of an identity can be handled. Large groups of identified names reduce the gain. |
| Carneiro Alves de Lima et al. (2024), `carneiro-2024` | A Rust program can add and withdraw rules while it runs. It keeps no grounds and has no negation. |
| Bienvenu (2020), `bienvenu-2020` | A survey reports that finding what is true in every consistent part of contradictory data is hard in general. |
| Gatterbauer et al. (2009), `gatterbauer-2009` | Contradicting beliefs of several users can be stored side by side. Storing nested beliefs in advance grows quickly. |
| Andrews (2025), `andrews-2025` | The Structured Assertion Record describes historical assertions with authority and evidence. A system that notices which conclusions new evidence affects is named as missing. |

## What the project infers

The parts we need exist separately. In these twelve works we did not find one system that combines attributed claims, exclusive alternatives, disputable rules, minimal grounds and earlier revisions. We also did not find minimal grounds for counts, or for denials that rest on a complete record. This describes a small selection of works and does not establish that the approach is new.

Several of the systems store their data in a relational database. The works therefore support an evaluation of our own and storage of our own for grounds. They do not show that historical records need storage of their own.

## To read next

- Deutch, Milo, Roy and Tannen (2014) on grounds for recursive rules in shared form, [DOI](https://doi.org/10.5441/002/icdt.2014.22)
- Eiter, Lukasiewicz and Predoiu (2016) on contradictory data where the rules can be wrong as well
- Amsterdamer, Deutch and Tannen (2011) on grounds for sums and counts, [DOI](https://doi.org/10.1145/1989284.1989302)
- Bradley and Pasin (2015) on factoid models of historical persons, [DOI](https://doi.org/10.1093/llc/fqt037)
- Research on temporal databases, which was not consulted
