//! Render a saved answer only after strict reproduction. Keep the question
//! intact: adding a condition before evaluation can change a count or dispute.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Write};

use ivory_kleio::record::{Claim, Statement};
use ivory_kleio::state::State;
use ivory_kleio::value::Value as Datum;
use serde_json::Value;

use super::{Failure, open};

pub(super) fn run(database: &str, path: &str, options: &[&str]) -> Result<(), Failure> {
    let mut filters = BTreeMap::new();
    for option in options.chunks(3) {
        let ["--match", name, value] = option else {
            return Err(super::USAGE.into());
        };
        if filters.insert(*name, *value).is_some() {
            return Err("give each variable only once".into());
        }
    }
    let report: Value = serde_json::from_slice(&std::fs::read(path)?)?;
    if report["version"] != 8 {
        return Err("explain requires a version 8 ask report".into());
    }
    let store = open(database)?;
    ivory_kleio::evidence::reproduce(&store, &report)?;
    if !filters.is_empty() && report.get("refusal").is_some() {
        return Err("the question was refused, omit --match to see the reason".into());
    }
    let matches = |f: &Value| {
        filters
            .iter()
            .all(|(k, v)| f["values"][*k].as_str() == Some(*v))
    };
    let outcomes = array(&report["outcomes"]);
    if !filters.is_empty()
        && !outcomes
            .iter()
            .any(|o| array(&o["findings"]).iter().any(matches))
    {
        return Err("no matching finding in the reproduced report".into());
    }

    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(
        out,
        "Revision {}   {}",
        report["revision"], report["question"]
    )?;
    if report["requested_by"].is_null() {
        writeln!(out, "Requester unrecorded")?;
    } else {
        writeln!(out, "Requested by {}", report["requested_by"])?;
    }
    writeln!(out, "View {}", report["view"])?;
    if let Some(refusal) = report.get("refusal") {
        writeln!(out, "Question refused {refusal}")?;
    } else {
        writeln!(out, "Operations {}", report["operations"])?;
    }
    if !filters.is_empty() {
        writeln!(
            out,
            "Matching findings only {}",
            serde_json::to_string(&filters)?
        )?;
    }
    let mut evidence = Evidence {
        state: store.state(),
        readings: BTreeSet::new(),
        reported: BTreeSet::new(),
        conditions: BTreeSet::new(),
    };
    for (i, outcome) in outcomes.iter().enumerate() {
        let findings: Vec<_> = array(&outcome["findings"])
            .iter()
            .enumerate()
            .filter(|(_, f)| matches(f))
            .collect();
        if !filters.is_empty() && findings.is_empty() {
            continue;
        }
        for (j, picks) in array(&outcome["combinations"]).iter().enumerate() {
            writeln!(out, "\nOutcome {i}, combination {j}   {picks}")?;
            evidence.conditions(picks);
            for &(n, finding) in &findings {
                writeln!(out, "  Finding {n}   {}", string(&finding["text"]))?;
                for value in finding["values"].as_object().unwrap().values() {
                    evidence.mention(&report, string(value));
                }
                // A merged outcome can hide grounds that only occur in one branch.
                let local = finding["by_combination"].get(j).unwrap_or(finding);
                evidence.proofs(&mut out, &report, local)?;
            }
            if filters.is_empty() {
                for gap in array(&outcome["gaps"]) {
                    writeln!(out, "  Gap {gap}")?;
                }
                for part in array(&outcome["subtotals"][j]) {
                    writeln!(out, "  Subtotal {}", summary(part))?;
                    evidence.proofs(&mut out, &report, part)?;
                }
                for cause in array(&outcome["refusal"]["causes"]) {
                    writeln!(out, "  Sum refused {}", summary(cause))?;
                    evidence.proofs(&mut out, &report, cause)?;
                }
                if findings.is_empty() {
                    writeln!(out, "  No finding")?;
                }
            }
        }
    }
    if filters.is_empty() {
        if outcomes.is_empty() && report["effort"]["combinations"] == 0 {
            writeln!(out, "No compatible combination reached evaluation.")?;
            evidence
                .conditions
                .extend(array(&report["relevant"]).iter().map(string));
        }
        for conflict in array(&report["contradiction_evidence"]) {
            evidence.conditions(&conflict["combination"]);
            writeln!(
                out,
                "\nContradiction {}   {}",
                conflict["kind"], conflict["combination"]
            )?;
            evidence.proof(
                &mut out,
                &report,
                &conflict["grounds"],
                &conflict["witness"],
            )?;
        }
    }
    evidence.records(&mut out, &report)?;
    out.flush()?;
    Ok(())
}

// The report was checked against a new version 8 result before rendering.
// Optional arrays (for example calculations) can be absent.
fn array(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

fn string(value: &Value) -> &str {
    value.as_str().expect("string in reproduced evidence")
}

fn summary(value: &Value) -> Value {
    Value::Object(
        value
            .as_object()
            .unwrap()
            .iter()
            .filter(|(k, _)| !matches!(k.as_str(), "grounds" | "grounds_truncated" | "witnesses"))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect(),
    )
}

struct Evidence<'a> {
    state: &'a State,
    readings: BTreeSet<&'a str>,
    reported: BTreeSet<&'a str>,
    conditions: BTreeSet<&'a str>,
}

impl<'a> Evidence<'a> {
    fn conditions(&mut self, picks: &'a Value) {
        for pick in array(picks) {
            self.conditions.extend(pick["member"].as_str());
            self.conditions
                .extend(array(&pick["neither"]).iter().map(string));
        }
    }

    // Record IDs are immutable. Resolve links from the structured statements
    // only if the cited record exists in the reproduced revision's dictionary.
    fn mention(&mut self, report: &Value, id: &'a str) {
        if report["reported"].get(id).is_some() {
            self.reported.insert(id);
        }
    }

    fn references(&mut self, report: &Value, statement: &'a Statement) {
        self.mention(report, statement.subject.as_str());
        if let Datum::Thing(id) = &statement.value {
            self.mention(report, id.as_str());
        }
    }

    fn proofs(
        &mut self,
        out: &mut impl Write,
        report: &'a Value,
        proofs: &'a Value,
    ) -> io::Result<()> {
        if proofs["grounds_truncated"] == true {
            writeln!(out, "    Further grounds omitted [truncated]")?;
        }
        for (i, grounds) in array(&proofs["grounds"]).iter().enumerate() {
            self.proof(out, report, grounds, &proofs["witnesses"][i])?;
        }
        Ok(())
    }

    fn proof(
        &mut self,
        out: &mut impl Write,
        report: &'a Value,
        grounds: &'a Value,
        witness: &'a Value,
    ) -> io::Result<()> {
        writeln!(out, "    Grounds {grounds}")?;
        self.readings.extend(array(grounds).iter().map(string));
        for (qualifies, part) in [(false, witness), (true, &witness["qualified_by"])] {
            if part.is_null() {
                continue;
            }
            if qualifies {
                writeln!(out, "    Qualification")?;
            }
            for at in array(&part["claims"]) {
                let id = string(&at[0]);
                self.readings.insert(id);
                let position = at[1].as_u64().unwrap() as usize;
                let claim = &report["interpretations"][id]["claims"][position];
                if let Some(Claim::Statement(statement)) = self.state.claim(&(id.into(), position))
                {
                    self.references(report, statement);
                }
                writeln!(out, "      Claim {at} {}", string(&claim["text"]))?;
                if let Some(operations) = claim.get("operations") {
                    writeln!(out, "        Rule operations {operations}")?;
                }
            }
            for id in array(&part["reported"]) {
                self.reported.insert(string(id));
                writeln!(out, "      Reported {id}")?;
            }
            for application in array(&part["applications"]) {
                writeln!(out, "      Application {application}")?;
            }
            for step in array(&part["calculations"]) {
                writeln!(out, "      Calculation {step}")?;
            }
        }
        Ok(())
    }

    fn records(mut self, out: &mut impl Write, report: &'a Value) -> io::Result<()> {
        let mut agents = BTreeSet::new();
        let mut traces = BTreeSet::new();
        let mut sources = BTreeSet::new();
        let mut seen = BTreeSet::new();
        agents.extend(report["requested_by"].as_str());
        agents.extend(report["view"]["agent"].as_str());
        // A declared premise contributes its provenance. Its statements need
        // separate witness positions before they count as evaluated inputs.
        while let Some(id) = self.readings.pop_first() {
            if !seen.insert(id) {
                continue;
            }
            let item = &report["interpretations"][id];
            agents.insert(string(&item["agent"]));
            traces.extend(array(&item["traces"]).iter().map(string));
            self.readings
                .extend(array(&item["premises"]).iter().map(string));
            writeln!(
                out,
                "\nInterpretation {id:?} by {} on {}   {}",
                item["agent"], item["made_on"], item["recorded_at"]
            )?;
            writeln!(out, "  Reason {}", item["grounds"])?;
            if item["assumed"] == true {
                writeln!(out, "  Assumed")?;
            }
            for (key, label) in [("premises", "Premises"), ("traces", "Traces")] {
                if !array(&item[key]).is_empty() {
                    writeln!(out, "  {label} {}", item[key])?;
                }
            }
            if !item["supersedes"].is_null() {
                writeln!(out, "  Replaces {}", item["supersedes"])?;
            }
        }
        let mut quoted = BTreeSet::new();
        while let Some(id) = self.reported.pop_first() {
            if !quoted.insert(id) {
                continue;
            }
            self.references(report, &self.state.reported()[id]);
            writeln!(out, "Reported {id:?}   {}", report["reported"][id])?;
        }
        for id in traces {
            let item = &report["traces"][id];
            sources.insert(string(&item["source"]));
            writeln!(
                out,
                "Trace {id:?} in {} at {}   {}",
                item["source"], item["locator"], item["recorded_at"]
            )?;
            writeln!(out, "  {} {}", item["kind"], item["content"])?;
        }
        for id in sources {
            writeln!(out, "Source {id:?}   {}", report["sources"][id])?;
        }
        if let Some(contexts) = report["contexts"].as_object() {
            for (id, item) in contexts {
                writeln!(out, "Report context {id:?}   {item}")?;
            }
        }
        // A choice names its original members. A selected replacement can
        // occupy their place, even through several consecutive corrections.
        // Keep these records separate from the proof of a finding.
        self.conditions
            .extend(array(&report["view"]["without"]).iter().map(string));
        for id in &seen {
            self.conditions
                .extend(report["interpretations"][id]["supersedes"].as_str());
        }
        while let Some(id) = self.conditions.pop_first() {
            let Some(item) = report["interpretations"].get(id) else {
                continue;
            };
            if seen.insert(id) {
                agents.insert(string(&item["agent"]));
                self.conditions.extend(item["supersedes"].as_str());
                writeln!(
                    out,
                    "Condition {id:?} by {}   {}",
                    item["agent"], item["recorded_at"]
                )?;
                writeln!(
                    out,
                    "  Reason {}   Premises {}   Replaces {}",
                    item["grounds"], item["premises"], item["supersedes"]
                )?;
            }
        }
        let mut about = BTreeSet::new();
        if let Some(choices) = report["alternatives"].as_object() {
            for (id, item) in choices {
                if array(&item["members"])
                    .iter()
                    .any(|m| seen.contains(string(m)))
                {
                    about.insert(id.as_str());
                    about.extend(array(&item["members"]).iter().map(string));
                    agents.insert(string(&item["agent"]));
                    writeln!(out, "Choice {id:?}   {item}")?;
                }
            }
        }
        for (events, key, label) in [
            ("decisions", "about", "Decision"),
            ("releases", "alternatives", "Release"),
        ] {
            for event in array(&report[events]) {
                let id = string(&event[key]);
                if seen.contains(id) || about.contains(id) {
                    agents.insert(string(&event["agent"]));
                    writeln!(out, "{label} {event}")?;
                }
            }
        }
        for id in agents {
            if let Some(agent) = report["agents"].get(id) {
                writeln!(out, "Agent {id:?}   {agent}")?;
            }
        }
        Ok(())
    }
}
