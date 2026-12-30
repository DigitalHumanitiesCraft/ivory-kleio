//! Machine-readable evidence for an answer. Each grouped finding retains
//! the grounds of each combination and their summary across combinations.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

use crate::answer::{Answer, Outcome, Pick, Question, Trigger, ask_in};
use crate::evaluate::{
    Application, Calculation, ConflictKind, Gap, Input, Reasons, Step, Subtotal, SumCause, Witness,
    WitnessOrder,
};
use crate::extent::Holds;
use crate::index::Use;
use crate::record::*;
use crate::select::Selection;
use crate::state::State;
use crate::store::Store;
use crate::text::{
    parse_question, show, show_answer, show_claim, show_found, show_gap, show_statement,
};
use crate::value::Value as Datum;
use crate::view::{Perspective, Unusable, View};

// Broad searches can inspect a whole register. Bound only supplementary search
// context, never the evaluator's findings, grounds or named interpretations.
const MAX_CANDIDATES: usize = 64;

fn ids(set: &BTreeSet<Id>) -> Vec<&str> {
    set.iter().map(Id::as_str).collect()
}

fn combinations(choices: &[BTreeSet<Pick>]) -> Vec<Vec<Value>> {
    choices.iter().map(combination).collect()
}

fn combination(picks: &BTreeSet<Pick>) -> Vec<Value> {
    picks
        .iter()
        .map(|pick| match pick {
            Pick::Member(id) => json!({"member":id.as_str()}),
            Pick::Neither(set) => json!({"neither":ids(set)}),
        })
        .collect()
}

fn gap(reason: &Gap) -> Value {
    let mut details = match reason {
        Gap::StyleOfDating(style) => json!({"kind":"style_of_dating","style":style.as_str()}),
        Gap::NoSuchDate(date) => json!({"kind":"no_such_date","date":show(date)}),
        Gap::Incomparable(a, b) => json!({"kind":"incomparable","values":[show(a),show(b)]}),
        Gap::Incalculable(a, b) => json!({"kind":"incalculable","values":[show(a),show(b)]}),
        Gap::IncompatibleUnits(units) => json!({
            "kind":"incompatible_units",
            "units":units.iter().map(|id| id.as_ref().map(Id::as_str)).collect::<Vec<_>>(),
        }),
        Gap::NothingFound => json!({"kind":"nothing_found"}),
        Gap::PossiblySame(a, b) => json!({"kind":"possibly_same","items":[a.as_str(),b.as_str()]}),
        Gap::PossiblyIncluded(id) => json!({"kind":"possibly_included","item":id.as_str()}),
        Gap::UnresolvedReference(id) => json!({"kind":"unresolved_reference","item":id.as_str()}),
        Gap::DisjointContexts(contexts) => {
            json!({"kind":"disjoint_contexts","contexts":ids(contexts)})
        }
        Gap::Incomplete { sum, missing } => json!({
            "kind":"incomplete","sum":sum.as_ref().map(show),"missing":ids(missing),
        }),
    };
    details["text"] = json!(show_gap(reason));
    details
}

fn inputs(used: &BTreeSet<Input>) -> Value {
    let mut claims = Vec::new();
    let mut reported = Vec::new();
    for input in used {
        match input {
            Input::Claim(id, at) => claims.push((id.as_str(), at)),
            Input::Reported(id) => reported.push(id.as_str()),
        }
    }
    json!({"claims":claims,"reported":reported})
}

fn function_name(function: &Function) -> &'static str {
    match function {
        Function::Add => "add",
        Function::Subtract => "subtract",
        Function::Multiply => "multiply",
        Function::Divide => "divide",
        Function::Span => "span",
        Function::From => "from",
        Function::Until => "until",
        Function::Or => "or",
    }
}

fn calculation(step: &Step) -> Value {
    let mut entry = match &step.calculation {
        Calculation::Apply(op, args, result) => {
            json!({"operation":function_name(op),"operands":args.iter().map(show).collect::<Vec<_>>(),"result":show(result)})
        }
        Calculation::InUnit(number, unit, result) => {
            json!({"operation":"in_unit","operands":[show(number),unit.as_str()],"result":show(result)})
        }
        Calculation::Compare(op, a, b, holds) => {
            let sign = crate::text::COMPARISONS
                .iter()
                .find(|(_, cmp)| cmp == op)
                .unwrap()
                .0;
            let result = match holds {
                Holds::Yes => "yes",
                Holds::No => "no",
                Holds::Possibly => "possibly",
            };
            json!({"operation":sign,"operands":[show(a),show(b)],"result":result})
        }
        Calculation::Sum(values, result) | Calculation::Subtotal(values, result) => {
            let (items, operands): (Vec<_>, Vec<_>) = values
                .iter()
                .map(|(id, value)| (id.as_str(), show(value)))
                .unzip();
            let operation = if matches!(step.calculation, Calculation::Subtotal(..)) {
                "subtotal"
            } else {
                "sum"
            };
            json!({"operation":operation,"items":items,"operands":operands,"result":show(result)})
        }
    };
    entry["at"] = match &step.rule {
        Some((id, i)) => json!([id.as_str(), i]),
        None => json!("question"),
    };
    entry
}

fn witnesses(reasons: &Reasons) -> Vec<Value> {
    reasons.witnesses().iter().map(witness).collect()
}

fn application(a: &Application) -> Value {
    let bindings: BTreeMap<_, _> = a.bindings.iter().map(|(k, v)| (k, show(v))).collect();
    let mut entry = match &a.conclusion {
        None => json!({"at":"question"}),
        Some(c) => json!({"at":[c.at.0.as_str(),c.at.1], "subject":c.subject.as_str(),
                    "property":c.property, "value":show(&c.value), "denied":c.denied}),
    };
    entry["bindings"] = json!(bindings);
    entry["within"] = json!(ids(&a.within));
    entry["holds"] = json!(certainty(a.holds));
    entry
}

fn witness(w: &Witness) -> Value {
    let mut result = inputs(&w.inputs);
    if !w.applications.is_empty() {
        result["applications"] =
            Value::Array(w.applications.iter().map(|a| application(a)).collect());
    }
    if !w.calculations.is_empty() {
        result["calculations"] = json!(
            w.calculations
                .iter()
                .map(|s| calculation(s))
                .collect::<Vec<_>>()
        );
    }
    if !w.qualified_by.is_empty()
        || !w.qualifications.is_empty()
        || !w.qualifying_applications.is_empty()
    {
        result["qualified_by"] = inputs(&w.qualified_by);
        if !w.qualifying_applications.is_empty() {
            result["qualified_by"]["applications"] = Value::Array(
                w.qualifying_applications
                    .iter()
                    .map(|a| application(a))
                    .collect(),
            );
        }
        if !w.qualifications.is_empty() {
            result["qualified_by"]["calculations"] = json!(
                w.qualifications
                    .iter()
                    .map(|s| calculation(s))
                    .collect::<Vec<_>>()
            );
        }
    }
    result
}

fn certainty(holds: Holds) -> &'static str {
    match holds {
        Holds::Yes => "certain",
        Holds::Possibly => "possible",
        Holds::No => "no",
    }
}

fn subtotal((part, reasons): (&Subtotal, &Reasons)) -> Value {
    let bindings: BTreeMap<_, _> = part.bindings.iter().map(|(k, v)| (k, show(v))).collect();
    json!({
        "property":part.property, "bindings":bindings, "within":ids(&part.within),
        "holds":certainty(part.holds), "sum":show(&part.sum), "missing":ids(&part.missing),
        "grounds":reasons.supports().iter().map(ids).collect::<Vec<_>>(),
        "grounds_truncated":reasons.truncated(), "witnesses":witnesses(reasons)
    })
}

fn outcome(part: &Outcome) -> Value {
    let findings: Vec<Value> = part
        .found
        .iter()
        .enumerate()
        .map(|(index, (found, reasons))| {
            let branches: Vec<_> = part
                .by_combination
                .iter()
                .map(|row| {
                    let reasons = &row[index];
                    json!({"grounds":reasons.supports().iter().map(ids).collect::<Vec<_>>(),
                       "grounds_truncated":reasons.truncated(),"witnesses":witnesses(reasons)})
                })
                .collect();
            let holds = certainty(found.holds);
            let values: BTreeMap<_, _> = found
                .values
                .iter()
                .map(|(key, value)| (key, show(value)))
                .collect();
            json!({
                "values":values,"holds":holds,"denied":found.denied,"within":ids(&found.within),
                "grounds":reasons.supports().iter().map(ids).collect::<Vec<_>>(),
                "by_combination":branches,
                "witnesses":witnesses(reasons),
                "grounds_truncated":reasons.truncated(), "text":show_found(found),
            })
        })
        .collect();
    let mut result = json!({
        "under":combinations(&part.under), "combinations":combinations(&part.combinations),
        "findings":findings, "gaps":part.gaps.iter().map(gap).collect::<Vec<_>>(),
    });
    if part.subtotals.iter().any(|branch| !branch.is_empty()) {
        let branches: Vec<Vec<_>> = part
            .subtotals
            .iter()
            .map(|branch| branch.iter().map(subtotal).collect())
            .collect();
        result["subtotals"] = json!(branches);
    }
    if !part.sum_refusal.is_empty() {
        let causes: Vec<_> = part.sum_refusal.iter().map(|(cause, reasons)| {
            let mut item = match cause {
                SumCause::RepeatedTarget { first, second, target } => json!({
                    "kind":"repeated_target","items":[first.as_str(),second.as_str()],"target":target.as_str(),
                }),
                SumCause::IncompatibleUnits {units,operands} => json!({
                    "kind":"incompatible_units","units":units.iter().map(|u|u.as_ref().map(Id::as_str)).collect::<Vec<_>>(),
                    "operands":operands.iter().map(|(entry,unit)| (entry.as_str(),unit.as_ref().map(Id::as_str))).collect::<BTreeMap<_,_>>(),
                }),
            };
            item["grounds"] = json!(reasons.supports().iter().map(ids).collect::<Vec<_>>());
            item["grounds_truncated"] = json!(reasons.truncated());
            item["witnesses"] = json!(witnesses(reasons));
            item
        }).collect();
        result["refusal"] = json!({"kind":"unsafe_sum","causes":causes});
    }
    result
}

fn exclusion(why: &Unusable) -> Value {
    match why {
        Unusable::SetAside => json!({"kind":"set_aside"}),
        Unusable::Withdrawn => json!({"kind":"withdrawn"}),
        Unusable::NotAdopted => json!({"kind":"not_adopted"}),
        Unusable::SupersededBy(id) => json!({"kind":"superseded","by":id.as_str()}),
        Unusable::PremiseUnusable(id) => json!({"kind":"premise_unusable","premise":id.as_str()}),
    }
}

/// Operations written in the question or rule. Inclusion does not imply
/// that each operation succeeded or that each rule fired.
fn operations(conditions: &[Condition], contexts: &mut BTreeSet<Id>) -> Vec<&'static str> {
    let mut names = Vec::new();
    for condition in conditions {
        match condition {
            Condition::Stated { within, value, .. } => {
                names.push("statement");
                contexts.extend(within.iter().cloned());
                expression(value, contexts, &mut names);
            }
            Condition::Compared(left, _, right) => {
                names.push("comparison");
                expression(left, contexts, &mut names);
                expression(right, contexts, &mut names);
            }
            Condition::Named(_, value) => {
                names.push("calculation");
                expression(value, contexts, &mut names);
            }
            Condition::Count { of, .. } => {
                names.push("count");
                names.extend(operations(of, contexts));
            }
            Condition::Sum { of, within, .. } => {
                names.push("sum");
                contexts.extend(within.iter().cloned());
                names.extend(operations(of, contexts));
            }
        }
    }
    names
}

fn expression(value: &Expression, contexts: &mut BTreeSet<Id>, names: &mut Vec<&'static str>) {
    match value {
        Expression::Term(Term::Fixed(value)) => contexts.extend(value.context().cloned()),
        Expression::Term(Term::Variable(_)) => {}
        Expression::Apply(function, arguments) => {
            names.push(function_name(function));
            for argument in arguments {
                expression(argument, contexts, names);
            }
        }
        Expression::InUnit(number, unit) => {
            if let Term::Fixed(Datum::Thing(id)) = unit {
                contexts.insert(id.clone());
            }
            names.push("in_unit");
            expression(number, contexts, names);
        }
    }
}

fn claim(one: &Claim, contexts: &mut BTreeSet<Id>) -> Value {
    let kind = match one {
        Claim::Rule(rule) => {
            contexts.extend(rule.within.iter().cloned());
            let mut names = operations(&rule.conditions, contexts);
            expression(&rule.value, contexts, &mut names);
            return json!({
                "kind":"rule","text":show_claim(one),"operations":names,
            });
        }
        Claim::Statement(statement) => {
            contexts.extend(statement.within.iter().cloned());
            contexts.extend(statement.value.context().cloned());
            "statement"
        }
        Claim::Single(_) => "single",
        Claim::Distinct(_) => "distinct",
        Claim::Disjoint(set) => {
            contexts.extend(set.iter().cloned());
            "disjoint"
        }
        Claim::Complete { .. } => "complete",
    };
    json!({"kind":kind,"text":show_claim(one)})
}

const REPORT_VERSION: u64 = 8;

fn agent_details(state: &State, agent: &Agent) -> Value {
    let kind = match agent.kind {
        AgentKind::Person => "person",
        AgentKind::Machine => "machine",
    };
    json!({"kind":kind,"name":agent.name,"recorded_at":state.recorded_at(&agent.id)})
}

/// Keep declared responsibility distinct from the perspective used for evaluation.
/// A refusal is itself reproducible. File or invocation errors remain errors.
pub fn query(
    store: &Store,
    revision: usize,
    perspective: &Perspective,
    without: &BTreeSet<Id>,
    question: &str,
    whole: bool,
    requested_by: Option<&Id>,
) -> Result<Value, String> {
    query_in(
        store,
        revision,
        perspective,
        without,
        question,
        (whole, None),
        requested_by,
    )
}

fn query_in(
    store: &Store,
    revision: usize,
    perspective: &Perspective,
    without: &BTreeSet<Id>,
    question: &str,
    (whole, legacy): (bool, Option<u64>),
    requested_by: Option<&Id>,
) -> Result<Value, String> {
    let earlier;
    let state = if revision == store.revision() {
        store.state()
    } else {
        earlier = store.at(revision).ok_or("no such revision")?;
        &earlier
    };
    let view = View::without(state, perspective, without);
    match parse_question(question) {
        Err(message) => render(
            &view,
            revision,
            question,
            whole,
            requested_by,
            Err(("syntax", message)),
        ),
        Ok(parsed) => {
            let order = if legacy == Some(2) {
                WitnessOrder::Version2
            } else if legacy.is_some() {
                WitnessOrder::BeforeBindings
            } else {
                WitnessOrder::First
            };
            let mut result = ask_in(&view, &parsed, whole, order);
            // Project before resolving any records used only by newer proofs.
            if let Some(version @ 1..=4) = legacy
                && let Ok(answer) = &mut result
            {
                answer.contradiction_evidence.clear();
                if version < 4 {
                    for part in &mut answer.outcomes {
                        part.subtotals.clear();
                    }
                }
            }
            render(
                &view,
                revision,
                question,
                whole,
                requested_by,
                result
                    .as_ref()
                    .map(|answer| (&parsed, answer))
                    .map_err(|error| (error.kind(), error.to_string())),
            )
        }
    }
}

/// Evidence includes current decisions and search context even when a session
/// can reuse the evaluation. Never reuse the previous revision's JSON.
pub(crate) fn render(
    view: &View,
    revision: usize,
    question: &str,
    whole: bool,
    requested_by: Option<&Id>,
    result: Result<(&Question, &Answer), (&str, String)>,
) -> Result<Value, String> {
    let requester = requested_by
        .map(|id| {
            view.state()
                .agent(id)
                .ok_or_else(|| format!("no requesting agent {id} at revision {revision}"))
        })
        .transpose()?;
    let refuse = |kind: &str, message: String| {
        let agent = match view.perspective() {
            Perspective::Open => None,
            Perspective::AdoptedBy(id) => Some(id.as_str()),
        };
        json!({
            "version":REPORT_VERSION,"question":question,"revision":revision,"agents":{},
            "view":{"agent":agent,"kind":if agent.is_some() {"adopted_by"} else {"open"},
                "without":ids(view.set_aside())},
            "refusal":{"kind":kind,"text":message},
        })
    };
    let mut result = match result {
        Err((kind, message)) => refuse(kind, message),
        Ok((parsed, answer)) => report(view, revision, question, parsed, answer),
    };
    result["evaluation"] = json!(if whole { "whole" } else { "selection" });
    result["engine"] = json!({"name":env!("CARGO_PKG_NAME"),"version":env!("CARGO_PKG_VERSION")});
    result["requested_by"] = json!(requested_by.map(Id::as_str));
    if let Some(agent) = requester {
        result["agents"][agent.id.as_str()] = agent_details(view.state(), agent);
    }
    Ok(result)
}

/// Recompute the request inside the supplied database. Treat the saved answer as
/// data only. It cannot supply records, a database path or a command to execute.
pub fn reproduce(store: &Store, saved: &Value) -> Result<(), String> {
    let invalid = "expected an ask report";
    let revision: usize = saved["revision"]
        .as_u64()
        .ok_or(invalid)?
        .try_into()
        .map_err(|_| invalid)?;
    let question = saved["question"].as_str().ok_or(invalid)?;
    let whole = match saved["evaluation"].as_str() {
        Some("selection") => false,
        Some("whole") => true,
        _ => return Err(invalid.into()),
    };
    let by = saved["requested_by"].as_str().map(Id::from);
    let perspective = saved["view"]["agent"]
        .as_str()
        .map_or(Perspective::Open, |name| {
            Perspective::AdoptedBy(name.into())
        });
    let without = saved["view"]["without"]
        .as_array()
        .ok_or(invalid)?
        .iter()
        .map(|v| v.as_str().map(Id::from).ok_or(invalid))
        .collect::<Result<BTreeSet<_>, _>>()?;
    let legacy = saved["version"].as_u64().filter(|v| matches!(v, 1..=7));
    if revision > store.revision() {
        return Err("no such revision".into());
    }
    let mut current = query_in(
        store,
        revision,
        &perspective,
        &without,
        question,
        (whole, legacy),
        by.as_ref(),
    )
    .map_err(|_| format!("cannot resolve /requested_by at revision {revision}"))?;
    // Project the fresh result only. Extra or altered fields in a saved
    // file still fail. Version 1 predates reference-checked sums.
    let original = saved["version"] == 1 && current.get("once_per").is_none();
    if (original || matches!(saved["version"].as_u64(), Some(2..=6)))
        && let Some(search) = current.get_mut("search")
    {
        search.as_object_mut().unwrap().remove("relevance");
    }
    if original || matches!(saved["version"].as_u64(), Some(2..=5)) {
        for section in [
            "agents",
            "sources",
            "traces",
            "contexts",
            "reported",
            "interpretations",
            "alternatives",
            "decisions",
            "releases",
        ] {
            let Some(records) = current.get_mut(section) else {
                continue;
            };
            let strip = |record: &mut Value| {
                record.as_object_mut().unwrap().remove("recorded_at");
            };
            match records {
                Value::Object(records) => records.values_mut().for_each(strip),
                Value::Array(events) => events.iter_mut().for_each(strip),
                _ => unreachable!("record section"),
            }
        }
    }
    if original || matches!(saved["version"].as_u64(), Some(2..=7)) {
        current["version"] = saved["version"].clone();
        let project_witness = |w: &mut Value| {
            let strip = |entry: &mut Value| {
                let fields = entry.as_object_mut().unwrap();
                fields.remove("applications");
                if saved["version"] == 2 {
                    fields.remove("calculations");
                }
            };
            strip(w);
            if let Some(q) = w.get_mut("qualified_by") {
                strip(q);
            }
        };
        if let Some(proofs) = current.get_mut("contradiction_evidence") {
            for proof in proofs.as_array_mut().unwrap() {
                project_witness(&mut proof["witness"]);
            }
        }
        let project = |part: &mut Value| {
            if original {
                part.as_object_mut().unwrap().remove("witnesses");
            } else {
                for witness in part["witnesses"].as_array_mut().unwrap() {
                    project_witness(witness);
                }
            }
        };
        for outcome in current
            .get_mut("outcomes")
            .and_then(Value::as_array_mut)
            .into_iter()
            .flatten()
        {
            for finding in outcome["findings"].as_array_mut().unwrap() {
                project(finding);
                for branch in finding["by_combination"].as_array_mut().unwrap() {
                    project(branch);
                }
            }
            if let Some(branches) = outcome.get_mut("subtotals") {
                for branch in branches.as_array_mut().unwrap() {
                    for part in branch.as_array_mut().unwrap() {
                        project(part);
                    }
                }
            }
            if let Some(refusal) = outcome.get_mut("refusal") {
                for cause in refusal["causes"].as_array_mut().unwrap() {
                    project(cause);
                }
            }
        }
    }
    if current != *saved {
        let current = current.as_object().expect("query reports are objects");
        let saved = saved.as_object().ok_or(invalid)?;
        let mut differences = Vec::new();
        for (field, value) in current {
            if saved.get(field) != Some(value) {
                differences.push(difference(format!("/{field}"), saved.get(field), value));
            }
        }
        // A refusal can replace an answer, or the last contradiction can
        // disappear. Name only sections defined by the report format.
        let mut unknown = false;
        for field in saved.keys().filter(|key| !current.contains_key(*key)) {
            match field.as_str() {
                "agents"
                | "alternatives"
                | "contexts"
                | "contradiction_evidence"
                | "contradictions"
                | "decisions"
                | "effort"
                | "error"
                | "interpretations"
                | "once_per"
                | "operations"
                | "outcomes"
                | "refusal"
                | "releases"
                | "relevant"
                | "reported"
                | "search"
                | "sources"
                | "text"
                | "traces"
                | "view" => {
                    differences.push(format!("/{field} (absent from recomputed report)"));
                }
                _ => unknown = true,
            }
        }
        if unknown {
            differences.push("root (unexpected field in saved report)".into());
        }
        return Err(format!(
            "the report differs from the recomputed result at {}",
            differences.join(", ")
        ));
    }
    Ok(())
}

// Show one location per changed section. Follow only the recomputed shape:
// keys and free text from an untrusted report must not reach the terminal.
fn difference(path: String, saved: Option<&Value>, current: &Value) -> String {
    let Some(saved) = saved else {
        return format!("{path} (missing in saved report)");
    };
    match (saved, current) {
        (Value::Object(old), Value::Object(new)) => {
            for (key, value) in new {
                if old.get(key) != Some(value) {
                    let part = key.replace('~', "~0").replace('/', "~1");
                    return difference(format!("{path}/{part}"), old.get(key), value);
                }
            }
            format!("{path} (unexpected field in saved report)")
        }
        (Value::Array(old), Value::Array(new)) => {
            for (index, value) in new.iter().enumerate() {
                if old.get(index) != Some(value) {
                    return difference(format!("{path}/{index}"), old.get(index), value);
                }
            }
            format!("{path}/{} (unexpected element in saved report)", new.len())
        }
        _ => {
            if path.starts_with("/effort/")
                && let (Some(a), Some(b)) = (saved.as_u64(), current.as_u64())
            {
                return format!("{path} (saved {a}, recomputed {b})");
            }
            path
        }
    }
}

/// Report a successful ask. The caller supplies its original question string
/// and the view at the same revision. Only a finding's grounds are evidence for
/// it. Search candidates, alternatives and decisions describe its context.
pub(crate) fn report(
    view: &View,
    revision: usize,
    question: &str,
    parsed: &Question,
    answer: &Answer,
) -> Value {
    let state = view.state();
    let viewer = match view.perspective() {
        Perspective::Open => None,
        Perspective::AdoptedBy(id) => Some(id),
    };
    let mut agents: BTreeSet<Id> = viewer.into_iter().cloned().collect();
    let invalid = |message: String| {
        json!({"version":REPORT_VERSION,"revision":revision,"question":question,
        "error":{"kind":"invalid_question","text":message}})
    };
    let mut contexts = BTreeSet::new();
    let (mut standing, mut reports, rules, limited) = Selection::candidates(view, parsed);
    if limited {
        reports.extend(state.reported().keys().cloned());
    }
    let exclusions = standing.exclusions();
    let truncated = exclusions.len() > MAX_CANDIDATES || rules.len() > MAX_CANDIDATES;
    let mention = |id: &Id, reports: &mut BTreeSet<Id>| {
        if state.reported().contains_key(id) {
            reports.insert(id.clone());
        }
    };
    let candidates: BTreeSet<_> = exclusions.keys().take(MAX_CANDIDATES).cloned().collect();
    let rules: BTreeSet<_> = rules.into_iter().take(MAX_CANDIDATES).collect();
    let mut pending = &answer.relevant | view.set_aside();
    pending.extend(candidates.iter().cloned());
    pending.extend(rules.iter().cloned());
    let resolve = |w: &Witness, pending: &mut BTreeSet<Id>, reports: &mut BTreeSet<Id>| {
        for input in w.inputs.iter().chain(&w.qualified_by) {
            match input {
                Input::Claim(id, _) => {
                    pending.insert(id.clone());
                }
                Input::Reported(id) => {
                    reports.insert(id.clone());
                }
            }
        }
    };
    for proof in answer.contradiction_evidence.values() {
        resolve(&proof.witness, &mut pending, &mut reports);
    }
    // Include explicit references even when a search fell back to the whole collection.
    for part in &answer.outcomes {
        for subtotal in part.subtotals.iter().flat_map(|branch| branch.keys()) {
            contexts.extend(subtotal.within.iter().cloned());
            contexts.extend(subtotal.sum.context().cloned());
            for value in subtotal.bindings.values() {
                contexts.extend(value.context().cloned());
                if let Datum::Thing(id) = value {
                    mention(id, &mut reports);
                }
            }
        }
        for reasons in part
            .by_combination
            .iter()
            .flatten()
            .chain(part.found.iter().map(|(_, r)| r))
            .chain(part.sum_refusal.values())
            .chain(part.subtotals.iter().flat_map(|branch| branch.values()))
        {
            pending.extend(reasons.supports().iter().flatten().cloned());
            for witness in reasons.witnesses() {
                resolve(witness, &mut pending, &mut reports);
            }
        }
        for (found, _) in &part.found {
            contexts.extend(found.within.iter().cloned());
            for value in found.values.values() {
                if let Datum::Thing(id) = value {
                    mention(id, &mut reports);
                }
            }
            contexts.extend(
                found
                    .values
                    .values()
                    .filter_map(|value| value.context().cloned()),
            );
        }
    }
    pending.extend(answer.conflicts.iter().flatten().cloned());
    standing.decide(view, &pending);
    let mut interpretations = json!({});
    let mut alternatives = json!({});
    let mut decisions = BTreeSet::new();
    let mut releases = BTreeSet::new();
    let mut traces = BTreeSet::new();
    while let Some(id) = pending.pop_first() {
        if interpretations.get(id.as_str()).is_some() {
            continue;
        }
        let Some(item) = state.interpretation(&id) else {
            return invalid(format!("no interpretation {id} in this revision"));
        };
        let excluded = standing.exclusions().get(&id);
        agents.insert(item.agent.clone());
        for claim in &item.claims {
            if let Claim::Statement(statement) = claim {
                mention(&statement.subject, &mut reports);
                if let Datum::Thing(id) = &statement.value {
                    mention(id, &mut reports);
                }
            }
        }
        traces.extend(item.traces.iter().cloned());
        pending.extend(item.premises.iter().chain(&item.supersedes).cloned());
        if let Some(Unusable::SupersededBy(by)) = excluded {
            pending.insert(by.clone());
        }
        interpretations[id.as_str()] = json!({
            "recorded_at":state.recorded_at(&id),
            "agent":item.agent.as_str(), "made_on":item.made_on, "grounds":item.grounds,
            "traces":ids(&item.traces), "premises":ids(&item.premises), "assumed":item.assumed,
            "supersedes":item.supersedes.as_ref().map(Id::as_str),
            "claims":item.claims.iter().map(|one|claim(one,&mut contexts)).collect::<Vec<_>>(),
            "exclusion":excluded.map(exclusion),
        });
        for usage in state.uses(&id) {
            match usage {
                Use::Decision(at) => {
                    decisions.insert(*at);
                }
                Use::Alternatives(key) if alternatives.get(key.as_str()).is_none() => {
                    let choice = state.choice(key).expect("indexed choice");
                    pending.extend(choice.members.iter().cloned());
                    agents.insert(choice.agent.clone());
                    alternatives[key.as_str()] = json!({
                        "recorded_at":state.recorded_at(key),
                        "members":ids(&choice.members),"exhaustive":choice.exhaustive,
                        "agent":choice.agent.as_str(),"grounds":choice.grounds,
                        "binds":state.binds(choice,viewer),
                    });
                    for event in state.uses(key) {
                        match event {
                            Use::Decision(at) => {
                                decisions.insert(*at);
                            }
                            Use::Release(at) => {
                                releases.insert(*at);
                            }
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
        }
    }
    let decisions: Vec<Value> = decisions
        .into_iter()
        .map(|at| {
            let event = &state.decisions()[at];
            agents.insert(event.agent.clone());
            let verdict = match event.verdict {
                Verdict::Adopt => "adopt",
                Verdict::Reject => "reject",
                Verdict::Withdraw => "withdraw",
            };
            json!({
                "about":event.about.as_str(), "agent":event.agent.as_str(), "verdict":verdict,
                "recorded_at":state.decision_location(at),
                "decided_on":event.decided_on, "grounds":event.grounds,
            })
        })
        .collect();
    let releases: Vec<Value> = releases
        .into_iter()
        .map(|at| {
            let event = &state.releases()[at];
            agents.insert(event.agent.clone());
            json!({
                "alternatives":event.alternatives.as_str(),"agent":event.agent.as_str(),
                "recorded_at":state.release_location(at),
                "grounds":event.grounds,
            })
        })
        .collect();
    let effort = answer.effort;
    let mut result = json!({
        "version":REPORT_VERSION,"revision":revision,"question":question,"operations":operations(&parsed.conditions,&mut contexts),
        "view":{
            "kind":if viewer.is_some() {"adopted_by"} else {"open"},
            "agent":viewer.map(Id::as_str),"without":ids(view.set_aside()),
        },
        "outcomes":answer.outcomes.iter().map(outcome).collect::<Vec<_>>(),
        "contradictions":answer.conflicts.iter().map(ids).collect::<Vec<_>>(),
        "relevant":ids(&answer.relevant),
        "search":{"excluded_candidates":ids(&candidates),"candidate_rules":ids(&rules),
                  "limit_reached":limited,"candidates_truncated":truncated},
        "effort":{"selected":effort.selected,"combinations":effort.combinations,
                  "search":effort.search,"steps":effort.steps},
        "text":show_answer(answer,true),
        "agents":{},"sources":{},"traces":{},"reported":{},"contexts":{},
    });
    if !answer.relevance.steps.is_empty() || !answer.conflicts.is_empty() {
        // Each added ID occurs once. The remainder was reached by the probes.
        let mut initial = answer.relevant.clone();
        let steps: Vec<_> = answer
            .relevance
            .steps
            .iter()
            .map(|step| {
                for id in &step.added {
                    initial.remove(id);
                }
                let mut item = match &step.via {
                    Trigger::Dispute(side) => json!({"via":"dispute","side":ids(side)}),
                    Trigger::Choice(group) => json!({"via":"choice","group":group}),
                    Trigger::ChoiceMember(member, group) => {
                        json!({"via":"choice_member","member":member.as_str(),"group":group})
                    }
                };
                item["added"] = json!(ids(&step.added));
                item
            })
            .collect();
        result["search"]["relevance"] = json!({"question":ids(&initial),"steps":steps});
        // Resolve declarations in the current view even when the effective
        // membership and the exact answer were reused across a release.
        if !answer.relevance.groups.is_empty() {
            let groups:Vec<_>=answer.relevance.groups.iter().map(|members| {
                json!({"members":ids(members),"records":standing.choice_records(members)})
            }).collect();
            result["search"]["relevance"]["groups"] = Value::Array(groups);
        }
    }
    if !answer.contradiction_evidence.is_empty() {
        result["contradiction_evidence"] = Value::Array(answer.contradiction_evidence.iter().map(|(picks, proof)| {
            let kind = match proof.kind {
                ConflictKind::Identity => "identity",
                ConflictKind::SingleValue => "single_value",
                ConflictKind::NotApplicable => "not_applicable",
                ConflictKind::Denial => "denial",
            };
            json!({"combination":combination(picks),"grounds":ids(&proof.grounds),"kind":kind,"witness":witness(&proof.witness)})
        }).collect());
    }
    if let Some(key) = &parsed.once_per {
        result["once_per"] = json!(key);
        result["operations"]
            .as_array_mut()
            .unwrap()
            .push(json!("once_per"));
    }
    result["interpretations"] = interpretations;
    result["alternatives"] = alternatives;
    result["decisions"] = Value::Array(decisions);
    result["releases"] = Value::Array(releases);
    for id in agents {
        let Some(agent) = state.agent(&id) else {
            return invalid(format!("no agent {id} in this revision"));
        };
        result["agents"][id.as_str()] = agent_details(state, agent);
    }
    for id in traces {
        let trace = state.trace(&id).expect("validated trace");
        let kind = match trace.kind {
            TraceKind::Feature => "feature",
            TraceKind::Wording => "wording",
        };
        result["traces"][id.as_str()] = json!({
            "recorded_at":state.recorded_at(&id),
            "source":trace.source.as_str(),"locator":trace.locator,"kind":kind,"content":trace.content,
        });
        let source = state.source(&trace.source).expect("validated source");
        let origin = match source.origin {
            Origin::Historical => "historical",
            Origin::Synthetic => "synthetic",
        };
        result["sources"][trace.source.as_str()] = json!({"origin":origin,"title":source.title,"recorded_at":state.recorded_at(&trace.source)});
    }
    // A report may itself quote another report. Resolve even cyclic references
    // once, without implying that anyone vouched for their content.
    while let Some(id) = reports.pop_first() {
        if result["reported"].get(id.as_str()).is_some() {
            continue;
        }
        if let Some(statement) = state.reported().get(&id) {
            mention(&statement.subject, &mut reports);
            if let Datum::Thing(id) = &statement.value {
                mention(id, &mut reports);
            }
            result["reported"][id.as_str()] =
                json!({"text":show_statement(statement),"recorded_at":state.recorded_at(&id)});
            contexts.extend(statement.within.iter().cloned());
            contexts.extend(statement.value.context().cloned());
        }
    }
    while let Some(id) = contexts.pop_first() {
        if let Some(context) = state.context(&id) {
            if let Some(parent) = &context.part_of
                && result["contexts"].get(parent.as_str()).is_none()
            {
                contexts.insert(parent.clone());
            }
            result["contexts"][id.as_str()] = json!({
                "recorded_at":state.recorded_at(&id),
                "label":context.label,"part_of":context.part_of.as_ref().map(Id::as_str)
            });
        }
    }
    result
}
