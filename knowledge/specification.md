---
title: Specification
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
created: 2026-09-05
updated: 2026-12-25
related: [project, research-methodology, architecture, testing]
---

# Specification

The H01–H11 entries are requirement candidates. Each needs a precise source passage or an explicit project rationale, defined scope and observable acceptance behavior before adoption as a domain baseline. [Research methodology](research-methodology.md) governs that transition.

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

## Operation requirements

Each operation needs preconditions, a result vocabulary and failure behavior. Its explicit inputs, context and rule version determine the specified core result. Unsupported or invalid input must remain distinguishable from a valid negative answer.

Source references and selected interpretations must remain available through supported processing. Exports must state what they preserve or approximate. Core operations must be callable independently of an LLM.

The research interface must support keyboard-accessible inspection of sources, alternatives and decisions. Review state must be understandable in text as well as through visual presentation.

The agent-facing contract must distinguish a generated proposal, formal validation and scholarly adoption. Retain actual model outputs and invocation records. A fresh invocation is a new activity and may produce a different proposal. The interpretation of a natural-language request must be visible in the proposed executable operation.

## Epics and user stories

The stories were written by an agent on 2026-12-25 from the user workflows this section held before, the requirement candidates and the [research questions](project.md#research-questions). No researcher has adopted a wording, and no occasion for adoption is documented. The repository records no conversation with a historian about the project. A historical collection remains to be selected ([Project](project.md#material-basis)), so no story can yet name a real source. The examples in the stories are synthetic or generic.

"Today" gives the state on 2026-12-25. The kernel and the agent harness are not implemented, and the repository contains no executable operation. Every story is therefore unmet, and its entry says how far the matter is specified.

Historian of financial sources. This scholar works with dated and valued entries, wants to order and sum them, and has to decide what an imprecise date or a historical unit means. Evidence: first application context in [Project](project.md#material-basis). The persona is inferred from this context.

Researcher who examines an interpretation. This scholar did not make the interpretation, or made it long ago, and has to judge what a result rests on. Evidence: objectives 5 and 6 in [Project](project.md#research-purpose), H07 on competing scholarly perspectives. The persona is inferred from these objectives.

### What an imprecise date permits one to say

The question is which statements about the order of events hold although the source leaves the date open.

#### US-01 A year that competing dates allow or exclude

*As a historian of financial sources, I want to ask whether an event could have happened in a given year when the source leaves several dates open, so that I do not order events more precisely than the source allows.*

Acceptance criterion: for an event dated to one of two years and for an event dated to the span between them, the researcher asks about a year in between, receives different answers, and can lead each answer back to the wording of the source.

Status: proposal (agent), 2026-12-25. Occasion open.

Today: not met. Behavior and expected answers are specified for synthetic records ([temporal case](../research-artefacts/cases/temporal-alternatives.md)).

Derivation:
- H01, H02, H05
- [Minimum prototype](#minimum-prototype)

#### US-02 Missing, open and inapplicable information

*As a historian of financial sources, I want to tell whether a value is missing in the source, left open by it or not applicable at all, so that I do not count silence as evidence.*

Acceptance criterion: in a result over several records the researcher recognises which records gave no answer and for which of these reasons.

Status: proposal (agent), 2026-12-25. Occasion open.

Today: not met. The distinction is a requirement candidate, and unknown values lie outside the minimum prototype.

Derivation:
- H02
- [Research methodology](research-methodology.md#phenomena-and-their-treatment)

### What an amount is worth in its context

The question is which amounts may be compared or summed when units and their relations depend on place and time.

#### US-03 A sum over historical units

*As a historian of financial sources, I want to sum amounts recorded in different units under a conversion I have chosen, so that I can compare payments and still see what the comparison assumes.*

Acceptance criterion: the researcher reads from a sum which entries went into it, which conversion was applied to each, and which entries could not be converted.

Status: proposal (agent), 2026-12-25. Occasion open.

Today: not met. Aggregation is a research objective without an acceptance case.

Derivation:
- H03, H05
- Objective 3 in [Project](project.md#research-purpose)

### What follows when an interpretation changes

The question is which results still stand after a researcher has read a source differently.

#### US-04 Results that rest on a revised assumption

*As a historian of financial sources, I want to change an assumption and learn which of my results rested on it, so that I can correct my argument where it is affected.*

Acceptance criterion: after changing one assumption, for instance the calendar, the researcher sees a list of the affected results and can compare each before and after the change.

Status: proposal (agent), 2026-12-25. Occasion open.

Today: not met. The workflow has requirement candidates and no acceptance case.

Derivation:
- H03, H06, H07

#### US-05 Two readings of the same source

*As a researcher who examines an interpretation, I want to set two scholars' readings of one passage against each other with their consequences, so that I can see where they really disagree.*

Acceptance criterion: for one passage the researcher sees both readings with author and grounds, asks both the same question, and returns to the state of either.

Status: proposal (agent), 2026-12-25. Occasion open.

Today: not met. The minimum prototype keeps interpretations apart by identifier and holds no revision history.

Derivation:
- H04, H06, H07, H08

### How far a machine's proposal can be relied on

The question is what a scholar can take over from an interpretation that an LLM has proposed.

#### US-06 A proposed interpretation examined and changed

*As a historian of financial sources, I want to have an interpretation of a vague passage proposed, examine its grounds and change it, so that the decision on the source remains mine.*

Acceptance criterion: for a passage such as "about 1700" the researcher sees the wording, the proposed span and the reason for its bounds, changes the span, and finds proposal and own decision recorded apart.

Status: proposal (agent), 2026-12-25. Occasion open.

Today: not met. The expected behavior is described for one synthetic passage ([agent case](../research-artefacts/cases/agent-interpretation.md)).

Derivation:
- H09, H10, H11
- Agent-facing contract in [Operation requirements](#operation-requirements)

#### US-07 A doubtful reading and a doubtful fact

*As a researcher who examines an interpretation, I want to tell whether a figure is doubtful because the machine may have misread it or because the source itself is unclear, so that I know whether to check the image or the history.*

Acceptance criterion: for two doubtful values, one from an extraction and one from an ambiguous source, the researcher names the kind of doubt of each, and no confidence of an LLM appears as historical probability.

Status: proposal (agent), 2026-12-25. Occasion open.

Today: not met. The distinction is a requirement candidate.

Derivation:
- H10

### What the epics leave out

Comparison with relational or graph implementations and the documentation website serve the research on the system. No story is derived from them.

## Minimum prototype

This is a proposed experimental contract, not an adopted general historical date model. It isolates one distinction with a Rust library, a callable example or small CLI, and a JSON save/load path.

### Scope and inputs

Each record describes one synthetic event and retains a record identifier, source identifier, source locator, original wording and interpretation identifier. The source record explicitly declares its synthetic origin.

The temporal interpretation has exactly one tagged form.

| Form | Meaning | Valid input |
|---|---|---|
| Exclusive alternatives | Exactly one of the exhaustively listed years applies | A nonempty list of distinct year labels |
| Inclusive interval | Any year from the lower through the upper bound is possible | Two year labels with lower bound at most upper bound |

For this experiment, a year label is an integer from 1 through 9999 in one declared synthetic year domain. The scope includes no historical calendar conversion, partial dates, open bounds, probability distributions or unknown values. Unsupported forms require an explicit error.

Records identify that domain. JSON snapshots declare their format version. The operation result declares the rule version used. Exact field names and version identifiers will be recorded with the implementation before persistence is relied upon.

### Operation and result

`could_occur_in_year(record, year)` asks whether the query year is permitted by the recorded interpretation. For alternatives it tests membership. For an interval it tests inclusive bounds. Its Boolean result expresses possibility within this restricted, exhaustive model.

The structured result includes the Boolean answer, query year, record and interpretation references, domain, rule version and applied rule. It must expose the alternatives or bounds that justify the answer. Explanations follow from those fields and need no model call.

Invalid years, empty or repeated alternatives, reversed bounds, unsupported variants and unknown snapshot versions produce declared errors. They must not be repaired silently or converted into a false answer.

### Acceptance

The [case result table](../research-artefacts/cases/temporal-alternatives.md#expected-behavior) is the semantic oracle. For alternatives 1700 or 1710, the answer for 1705 is false. For the inclusive interval 1700 through 1710, it is true.

A complete experiment must also demonstrate the following behavior.

1. Both forms permit 1700 and 1710 and exclude 1699 and 1711.
2. A single alternative and a one-year interval permit that year and no other year.
3. Each result exposes the interpretation and applied rule.
4. JSON save and reload preserve identifiers, source wording, domain, temporal variant and answers for the same inputs and rule version.
5. Malformed or unsupported inputs return the specified errors.
6. A documented command runs the example from a fresh checkout with the declared toolchain.

This provides bounded evidence for H01, H02, H05 and H08. Snapshot round trips do not establish database transactions, revision history or crash recovery. The experiment does not implement the later agent case.

## Website and later integration

[Website specification](website-specification.md) owns public learning paths and publication criteria. A later browser demonstration should call this same operation through WebAssembly. A harness subsequently invokes tested operations through a typed interface.

## Decisions

| Subject | Position | Status |
|---|---|---|
| Name and repository | Ivory KLEIO, public DigitalHumanitiesCraft/ivory-kleio | Established |
| Repository and website language | English | Established |
| Method | Promptotyping with maintained knowledge and source analysis | Established |
| Core language | Rust | Established |
| Licensing | Original text CC BY 4.0, code MIT | Established |
| Domain baseline | Requires systematic reconstruction of the relevant primary corpus | Established research constraint |
| Current implementation | Website source, documentation, source inventory and synthetic cases | Observed |
| First executable target | Temporal alternatives, one operation and JSON round trip | Proposed experiment |
| Research interface | Agent harness over independently callable kernel operations | Proposed direction |
| Website format | Neutral research specification with factual, precise text | Established by project owner |
| Site framework | Astro with Starlight, npm and Node.js 24 | Implemented source |
| Website publication | Build completion and review remain pending | Open |
| Browser operation adapter | Rust WebAssembly | Proposed technical choice |
| General object model, storage and harness runtime | Determine from requirements and experiments | Open |
