"""Plant faults in the program, one at a time, and check that a test notices each.

A test that never fails proves nothing. This script copies the repository into
temporary folders, replaces one piece of code in a copy, runs the test that has to
notice it, and restores the code. The repository itself is never changed. A fault that
does not compile, or whose code no longer exists, counts as a failure of this script,
so the list has to be kept up to date with the code.

Usage: python scripts/planted_faults.py [--jobs N] [NAME ...]
"""

import argparse
import os
import shutil
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from queue import Queue
from typing import NamedTuple

ROOT = Path(__file__).resolve().parent.parent
COPIED = ["src", "tests", "cases", "examples", "knowledge", "research-artefacts"]
FILES = ["Cargo.toml", "Cargo.lock", "rust-toolchain.toml"]
TIME_LIMIT = 300


class Fault(NamedTuple):
    name: str
    file: str
    code: str
    fault: str
    # The test program that has to notice it, or "lib" for the tests inside the crate.
    test: str


FAULTS = [
    Fault(
        "literal lookup charges absent properties",
        "src/evaluate.rs",
        "let Some(entries) = model.index.get(property) else {\n                return false;",
        "let Some(entries) = model.index.get(property) else {\n                return true;",
        "selection",
    ),
    Fault(
        "literal lookup drops the first matching occurrence",
        "src/evaluate.rs",
        "matches.iter().map(|&at| &self.facts[at]).collect()",
        "matches.iter().skip(1).map(|&at| &self.facts[at]).collect()",
        "selection",
    ),
    Fault(
        "explanation cites a merged witness in every combination",
        "src/bin/ivory/explain.rs",
        'finding["by_combination"].get(j).unwrap_or(finding)',
        "finding",
        "explain",
    ),
    Fault(
        "explanation accepts an unverified answer",
        "src/bin/ivory/explain.rs",
        "ivory_kleio::evidence::reproduce(&store, &report)?;",
        "let _ = &store;",
        "explain",
    ),
    Fault(
        "impact uses only merged grounds",
        "src/text.rs",
        "item.ways.extend(local.supports());",
        "item.ways.extend(reasons.supports());",
        "program",
    ),
    Fault(
        "a repeated date can precede itself",
        "src/evaluate.rs",
        "if self.exact && a.is_range() && same_operand(left, right) =>",
        "if false =>",
        "calculations",
    ),
    Fault(
        "independent entries share an operand",
        "src/evaluate.rs",
        "left == right && determined(left)",
        "determined(left) && determined(right)",
        "calculations",
    ),
    Fault(
        "a square crossing zero loses its minimum",
        "src/extent.rs",
        "(Some(zero), square(Some(a.min(-b)))?)",
        "(square(Some(a))?, square(Some(a.min(-b)))?)",
        "calculations",
    ),
    Fault(
        "a disputed calendar settles a conflict too soon",
        "src/evaluate.rs",
        "level.insert(property, 1);",
        "level.insert(property, 0);",
        "calculations",
    ),
    Fault(
        "selection ignores a rule with a repeated operand",
        "src/select/lookup.rs",
        "self.ask_rule(place, row, accepts);",
        "if !matches!(&rule.value, Expression::Apply(_, args) "
        "if args.len() == 2 && args[0] == args[1]) { self.ask_rule(place, row, accepts); }",
        "selection",
    ),
    Fault(
        "a refusal conceals missing evidence sections",
        "src/evidence.rs",
        '| "outcomes"',
        '| "unrecognised_outcomes"',
        "program",
    ),
    Fault(
        "a replay prints an untrusted requester",
        "src/evidence.rs",
        '.map_err(|_| format!("cannot resolve /requested_by at revision {revision}"))?',
        "?",
        "program",
    ),
    Fault(
        "replay treats a missing nullable field as an explicit null",
        "src/evidence.rs",
        "if saved.get(field) != Some(value) {",
        "if saved.get(field).unwrap_or(&Value::Null) != value {",
        "program",
    ),
    Fault(
        "replay hides an evidence change behind the first difference",
        "src/evidence.rs",
        'differences.join(", ")',
        "differences[0]",
        "program",
    ),
    Fault(
        "a named conclusion delays a settled conflict",
        "src/evaluate.rs",
        "used && calculated(value)",
        "calculated(value)",
        "bindings",
    ),
    Fault(
        "a scan that fits exactly is refused",
        "src/evaluate.rs",
        " > MAX_STEPS.saturating_sub(used)",
        " >= MAX_STEPS.saturating_sub(used)",
        "lib",
    ),
    Fault(
        "the same rule can change subject during reduction",
        "src/evaluate.rs",
        "app.covers(old)",
        "old.conclusion.as_ref().unwrap().at == app.conclusion.as_ref().unwrap().at",
        "bindings",
    ),
    Fault(
        "an unfinished round can decide a contradiction",
        "src/evaluate.rs",
        "round == 0 || !model.uses_calculated_filter(&conflict.witness)",
        "true",
        "bindings",
    ),
    Fault(
        "an earlier refusal is grouped by newer fields",
        "src/answer.rs",
        "reasons.omit_applications();",
        "let _ = reasons;",
        "bindings",
    ),
    Fault(
        "the question loses its unselected bindings",
        "src/answer.rs",
        "row.record_application(None);",
        "",
        "bindings",
    ),
    Fault(
        "qualifying applications enter the direct proof",
        "src/evaluate.rs",
        "include(&mut w.qualifying_applications, &source.applications);",
        "include(&mut w.applications, &source.applications);",
        "calculations",
    ),
    Fault(
        "historical records are assigned to the first revision",
        "src/store.rs",
        "RecordLocation { revision, position }",
        "RecordLocation { revision: 1, position }",
        "recording",
    ),
    Fault(
        "the first decision is cited again after another adoption",
        "src/evidence.rs",
        "state.decision_location(at)",
        "state.decision_location(0)",
        "recording",
    ),
    Fault(
        "a filtered release is located by its event index",
        "src/evidence.rs",
        "state.release_location(at)",
        'json!({"revision":revision, "position":at})',
        "recording",
    ),
    Fault(
        "trace position counts only occurrences",
        "src/bin/ivory.rs",
        '"position":position, "id":trace.id.as_str()',
        '"position":0, "id":trace.id.as_str()',
        "program",
    ),
    Fault(
        "a reduction permits a previously blocked rule",
        "src/answer.rs",
        "&& original.permits_reduction(reduced)",
        "",
        "contradictions",
    ),
    Fault(
        "a third name hides an established difference",
        "src/evaluate.rs",
        "unresolved.push((b, reasons));",
        "",
        "contradictions",
    ),
    Fault(
        "a count combines disjoint contexts",
        "src/evaluate.rs",
        "if self.never_together(&scope, &scope).is_some()",
        "if false",
        "contradictions",
    ),
    Fault(
        "a count loses the scope of its exclusions",
        "src/evaluate.rs",
        "answer.within.extend(scope);",
        "",
        "contradictions",
    ),
    Fault(
        "only the first proof of each counted item is considered",
        "src/evaluate.rs",
        "if group.first().is_none_or(|first| first.holds == row.holds)",
        "if group.is_empty()",
        "contradictions",
    ),
    Fault(
        "a named scope hides a count in the first pass",
        "src/evaluate.rs",
        "next.push(possible);",
        "",
        "contradictions",
    ),
    Fault(
        "the context index overlooks separation",
        "src/select/names.rs",
        "self.meet_part(claim, true);",
        "",
        "contradictions",
    ),
    Fault(
        "a count loses the separation that excluded a matching record",
        "src/evaluate.rs",
        "blocked.push(hit.reasons.and(&fact.reasons).and(&reasons));",
        "",
        "contradictions",
    ),
    Fault(
        "two names of a single item require a joint scope",
        "src/evaluate.rs",
        "names.insert(value.clone(), known.unwrap_or(things.len()));",
        "names.insert(value.clone(), names.len());",
        "contradictions",
    ),
    Fault(
        "the context needed for a contradiction disappears",
        "src/evaluate.rs",
        "grounds.extend(self.state.closure(id));",
        "",
        "contradictions",
    ),
    Fault(
        "minimization keeps the old conflicting claims",
        "src/answer.rs",
        "conflict = reduced.clone();",
        "",
        "contradictions",
    ),
    Fault(
        "a repeated conflict loses its excluded combination",
        "src/answer.rs",
        "contradiction_evidence.insert(branch, proof);",
        "if contradiction_evidence.is_empty() { contradiction_evidence.insert(branch,proof); }",
        "contradictions",
    ),
    Fault(
        "a changed proof of contradiction is reused",
        "src/revision.rs",
        "|| a.contradiction_evidence != b.contradiction_evidence\n",
        "\n",
        "contradictions",
    ),
    Fault(
        "shortened subtotal grounds appear complete after withdrawal",
        "src/session.rs",
        ".flat_map(|branch| branch.values())",
        ".flat_map(|branch| branch.values()).take(0)",
        "subtotals",
    ),
    Fault(
        "a prior link settles an ambiguous reference",
        "src/evaluate.rs",
        "self.reference(&entry, property, &scope, gaps)",
        "self.reference(&entry, property, &out.within, gaps)",
        "subtotals",
    ),
    Fault(
        "a repeated price appears to be missing",
        "src/evaluate.rs",
        "keep_general_proofs(self.state, &mut values);",
        "",
        "subtotals",
    ),
    Fault(
        "selection omits mutually exclusive price contexts",
        "src/select/names.rs",
        "self.meet_part(claim, true);",
        "",
        "subtotals",
    ),
    Fault(
        "the first price hides a conflicting context",
        "src/evaluate.rs",
        "membership.clone()",
        "out.within.clone()",
        "subtotals",
    ),
    Fault(
        "equal gaps lose the alternative subtotal",
        "src/answer.rs",
        "outcome.subtotals.push(part.1.subtotals);",
        "",
        "subtotals",
    ),
    Fault(
        "the subtotal loses its operands",
        "src/evaluate.rs",
        "Calculation::Subtotal(amounts, value.clone())",
        "Calculation::Subtotal(Vec::new(), value.clone())",
        "subtotals",
    ),
    Fault(
        "a change of subtotal witness goes unreported",
        "src/revision.rs",
        " || before.subtotal_witnesses != after.subtotal_witnesses",
        "",
        "subtotals",
    ),
    Fault(
        "the calculated filter of a proven zero is lost",
        "src/evaluate.rs",
        ".map(|reasons| reasons.and(&filter.reasons))",
        "",
        "calculations",
    ),
    Fault(
        "a shift by whole years discards a fraction of a day",
        "src/evaluate.rs",
        ".checked_add(&day.fract())",
        ".checked_add(&Number::zero())",
        "calculations",
    ),
    Fault(
        "an old cycle uses the current choice of witness",
        "src/evidence.rs",
        "WitnessOrder::Version2",
        "WitnessOrder::First",
        "calculations",
    ),
    Fault(
        "a later cycle replaces a direct witness",
        "src/evaluate.rs",
        "derived[at].reasons.or(&fact.reasons)",
        "fact.reasons.or(&derived[at].reasons)",
        "witnesses",
    ),
    Fault(
        "comparison evidence uses the other bound",
        "src/evaluate.rs",
        "Calculation::Compare(comparison, known.0, known.1, holds)",
        "Calculation::Compare(comparison, known.1, known.0, holds)",
        "calculations",
    ),
    Fault(
        "a calculation loses its second operand",
        "src/evaluate.rs",
        "operands.push(second);",
        "",
        "calculations",
    ),
    Fault(
        "selection skips calculated rules",
        "src/select/lookup.rs",
        "self.ask_rule(place, row, accepts);",
        "if !matches!(rule.value, Expression::Apply(..)) { self.ask_rule(place, row, accepts); }",
        "calculations",
    ),
    Fault(
        "only the latest commit identifies the history",
        "src/session.rs",
        "log::checksum(script::write(commits).as_bytes())",
        "log::checksum(script::write(&commits[commits.len().saturating_sub(1)..]).as_bytes())",
        "checkpoint",
    ),
    Fault(
        "an unknown checkpoint version with a valid checksum is accepted",
        "src/session.rs",
        "saved.version != 1 || ",
        "",
        "checkpoint",
    ),
    Fault(
        "historical reports forget a registered exclusion",
        "src/session.rs",
        "&kept.without,\n            &kept.text,",
        "&BTreeSet::new(),\n            &kept.text,",
        "checkpoint",
    ),
    Fault(
        "a checkpoint accepts another history at the same revision",
        "src/session.rs",
        "if saved.history != Checkpoint::history(&self.store, at)? {",
        "if at > self.revision() {",
        "checkpoint",
    ),
    Fault(
        "a checkpoint accepts a changed question",
        "src/session.rs",
        " || saved.checksum() != saved.checksum",
        "",
        "checkpoint",
    ),
    Fault(
        "resuming skips the first intervening revision",
        "src/session.rs",
        "for commit in &self.store.commits()[at..] {",
        "for commit in self.store.commits()[at..].iter().skip(1) {",
        "checkpoint",
    ),
    Fault(
        "resuming drops the exclusions",
        "src/session.rs",
        "definition.without.into_iter().map(Id::from).collect(),",
        "BTreeSet::new(),",
        "checkpoint",
    ),
    Fault(
        "the projection leaks into sum membership",
        "src/evaluate.rs",
        "let mut rows = self.solve_with(of, inner, gaps);",
        "let mut rows = self.solve_with(of, row.apart(), gaps);",
        "reference_sums",
    ),
    Fault(
        "amounts lose their contexts in the first pass",
        "src/evaluate.rs",
        "for found in values {\n                    out.within.extend(found.within.iter().cloned());",
        "for found in values {",
        "reference_sums",
    ),
    Fault(
        "a repeated reference narrows the scope",
        "src/evaluate.rs",
        "keep_general_proofs(self.state, &mut matches);",
        "",
        "reference_sums",
    ),
    Fault(
        "a comparison treats a shortened refusal as complete",
        "src/revision.rs",
        "*changed = None;",
        "*changed = Some(false);",
        "reference_sums",
    ),
    Fault(
        "selection ignores the counting relation",
        "src/select.rs",
        "let mut search = Search::new(view, limit);\n        let probes = question.probes();\n        search.ask(&probes);\n        Self::finish(search)",
        "let mut search = Search::new(view, limit);\n        search.ask(&question.conditions);\n        Self::finish(search)",
        "reference_sums",
    ),
    Fault(
        "a repeated target silently loses its refusal",
        "src/evaluate.rs",
        "complete && causes.is_empty()",
        "causes.clear(); complete",
        "reference_sums",
    ),
    Fault(
        "a reference outside the context is allowed",
        "src/evaluate.rs",
        "self.reference(&entry, property, &scope, gaps)",
        "self.reference(&entry, property, &BTreeSet::new(), gaps)",
        "reference_sums",
    ),
    Fault(
        "shortened refusal proofs look conclusive",
        "src/session.rs",
        "|| o.sum_refusal.values().any(|r| r.truncated())",
        "",
        "reference_sums",
    ),
    Fault(
        "possible identity depends on operand order",
        "src/revision.rs",
        "GapKey::Pair(a.min(b), a.max(b))",
        "GapKey::Pair(a, b)",
        "stagville",
    ),
    Fault(
        "an earlier insertion can change the chosen conflict",
        "src/evaluate.rs",
        "for interpretation in active.iter().filter_map(|id| state.interpretation(id)) {",
        "for interpretation in state.in_order(active) {",
        "disputes",
    ),
    Fault(
        "a common premise suffices for a shortened dispute",
        "src/answer.rs",
        "if let Some(side) = dispute.covered_way() {",
        "if let Some(side) = dispute.supports().iter().find(|s| !s.is_disjoint(&found)) {",
        "disputes",
    ),
    Fault(
        "the search ignores every hidden way",
        "src/answer.rs",
        "if unresolved {",
        "if unresolved && false {",
        "disputes",
    ),
    Fault(
        "one condition covers the entire rule",
        "src/evaluate.rs",
        "(Coverage::Outside, _) | (_, Coverage::Outside) => Coverage::Outside,",
        "(Coverage::Outside, _) | (_, Coverage::Outside) => Coverage::All,",
        "disputes",
    ),
    Fault(
        "replay cites an unrelated displayed way",
        "src/evaluate.rs",
        "Coverage::Via(way) => Some(way),",
        "Coverage::Via(_) => Some(self.first()),",
        "disputes",
    ),
    Fault(
        "a choice loses its original declarations",
        "src/evidence.rs",
        "standing.choice_records(members)",
        "Vec::<String>::new()",
        "disputes",
    ),
    Fault(
        "the report omits a step of relevance",
        "src/evidence.rs",
        '"steps":steps',
        '"steps":steps.get(1..).unwrap_or_default()',
        "disputes",
    ),
    Fault(
        "the first claim is always used",
        "src/evaluate.rs",
        "Input::Claim(interpretation.id.clone(), at)",
        "Input::Claim(interpretation.id.clone(), 0)",
        "witnesses",
    ),
    Fault(
        "a count discards its contributing claims",
        "src/evaluate.rs",
        "chosen.witnesses = Arc::new(vec![witness.clone()]);",
        "",
        "witnesses",
    ),
    Fault(
        "a possible counterexample is omitted",
        "src/evaluate.rs",
        "missing.reasons.qualify(&positive.reasons);",
        "",
        "witnesses",
    ),
    Fault(
        "a question skips reported evidence",
        "src/select/lookup.rs",
        "self.want_reported(subject.as_ref());",
        "",
        "witnesses",
    ),
    Fault(
        "a failed first pass counts as exact work",
        "src/session.rs",
        "let evaluated = reach.is_ok();",
        "let evaluated = true;",
        "lib",
    ),
    Fault(
        "shortened grounds are treated as complete",
        "src/session.rs",
        "truncated(a) || truncated(b)",
        "false",
        "session",
    ),
    Fault(
        "wider search repeats an unchanged exact evaluation",
        "src/session.rs",
        "&& answer.relevant == reach.relevant",
        "&& false && answer.relevant == reach.relevant",
        "session",
    ),
    Fault(
        "empty searches never become productive",
        "src/select/lookup.rs",
        "probes.insert(pattern);",
        "if !self.state.statements(&pattern).is_empty() { probes.insert(pattern); }",
        "session",
    ),
    Fault(
        "a withdrawal cannot affect a kept answer",
        "src/select.rs",
        "visited(&d.about) || state.choice(&d.about).is_some()",
        "state.choice(&d.about).is_some()",
        "session",
    ),
    Fault(
        "an unrelated change reevaluates every question",
        "src/session.rs",
        "if let Some(old) = &mut self.inputs {",
        "if let Some(old) = self.inputs.as_mut().filter(|_| false) {",
        "lib",
    ),
    Fault(
        "agreement reuses the first reading's grounds",
        "src/answer.rs",
        "outcome.by_combination.push(grounds(&part.0));",
        "outcome.by_combination.push(grounds(&outcome.found));",
        "evidence",
    ),
    Fault(
        "a calculation vanishes from the rule head",
        "src/evidence.rs",
        "expression(&rule.value, contexts, &mut names);",
        "",
        "evidence",
    ),
    Fault(
        "equal prefixes hide a change of grounds",
        "src/revision.rs",
        "supports = None;",
        "supports = Some(false);",
        "revision",
    ),
    Fault(
        "stale edits are accepted",
        "src/revision.rs",
        "if store.revision() != expected_revision {",
        "if store.revision() < expected_revision {",
        "revision",
    ),
    Fault(
        "selection omits the amounts of a sum",
        "src/select/conditions.rs",
        "let end = End::Look(item, property);",
        "let end = End::Look(item, &property[..0]);",
        "selection",
    ),
    # What follows from the records
    Fault(
        "refused commit leaves its first record behind",
        "src/store.rs",
        "            self.state = built(&self.commits);",
        "",
        "store",
    ),
    Fault(
        "ignored contradiction",
        "src/answer.rs",
        "    if let Some(conflict) = model.first_conflict.as_ref() {\n        *steps",
        "    if let Some(conflict) = model.first_conflict.as_ref().filter(|_| false) {\n        *steps",
        "evaluation",
    ),
    Fault(
        "ignored contradiction between two single values",
        "src/evaluate.rs",
        "            if one != Holds::No\n                || fact.holds != Holds::Yes",
        "            if one != Holds::No\n                || fact.holds == Holds::Yes",
        "evaluation",
    ),
    Fault(
        "ignored release",
        "src/state.rs",
        "        !released(&|agent| self.may_end(agent, &choice.agent).is_ok())",
        "        true",
        "rules",
    ),
    Fault(
        "missing premise",
        "src/state.rs",
        "                open.extend(&interpretation.premises);",
        "",
        "evaluation",
    ),
    Fault(
        "machine divides the view of a person",
        "src/state.rs",
        "            if self.agents[&choice.agent].kind == AgentKind::Machine {\n"
        "                return false;\n            }\n",
        "",
        "rules",
    ),
    Fault(
        "replacement of a withdrawn member is lost",
        "src/view.rs",
        "replaced.get(member).copied().unwrap_or(member)",
        "member",
        "evaluation",
    ),
    Fault(
        "uncertain occasion makes a count uncertain",
        "src/evaluate.rs",
        "            holds: Holds::Yes,\n            ..self.clone()",
        "            holds: self.holds,\n            ..self.clone()",
        "rules",
    ),
    Fault(
        "disputes are not looked for",
        "src/answer.rs",
        "        for dispute in &model.disputes {",
        "        for dispute in model.disputes.iter().take(0) {",
        "disputes",
    ),
    Fault(
        "possible contradictions of a single value are not noted",
        "src/evaluate.rs",
        "            if disputed {",
        "            if false {",
        "rules",
    ),
    Fault(
        "unknown numbers are taken for one number",
        "src/evaluate.rs",
        "            let mut disputed = !fact.value.is_name();",
        "            let mut disputed = false;",
        "rules",
    ),
    Fault(
        "possible contradictions of two names are not noted",
        "src/evaluate.rs",
        "                if let Some(same) = same {\n"
        "                    sides = sides.or(&same);\n                }\n",
        "",
        "rules",
    ),
    Fault(
        "a complete record denies something of a number",
        "src/evaluate.rs",
        "if !matches!(subject, None | Some(Value::Thing(_))) {",
        "if false {",
        "selection",
    ),
    Fault(
        "second names of the contexts an open unit stands for are not followed",
        "src/select/conditions.rs",
        "for unit in self.state.contexts() {\n                self.accept_names(unit);",
        "for unit in self.state.contexts().take(0) {\n                self.accept_names(unit);",
        "selection",
    ),
    Fault(
        "a value that differs from itself is no contradiction to the selection",
        "src/select/conflicts.rs",
        "one != fact || itself",
        "one != fact",
        "selection",
    ),
    Fault(
        "a disputed second name of a unit is not followed",
        "src/select/conflicts.rs",
        "            if self.state.has_context(id) {",
        "            if false {",
        "selection",
    ),
    Fault(
        "missing values are taken for unknown numbers",
        "src/value.rs",
        "self.is_name() == other.is_name() && absent(self) == absent(other)",
        "self.is_name() == other.is_name() || absent(self) == absent(other)",
        "rules",
    ),
    # Searching and selecting
    Fault(
        "search by thing ignores the value",
        "src/index.rs",
        "value.is_none() || value_of(place) == *value",
        "value.is_none() || value_of(place) != *value",
        "lib",
    ),
    Fault(
        "rule is not found by its conditions",
        "src/index.rs",
        "            self.property(property).used.push(place.clone());",
        "            self.property(property);",
        "lib",
    ),
    Fault(
        "reported date is not found by its style",
        "src/index.rs",
        "            push(&mut self.dated, style, (id.clone(), 0));",
        "",
        "lib",
    ),
    Fault(
        "other members of a choice are not selected",
        "src/select.rs",
        "in self.standing.rivals(&id) {",
        "in self.standing.rivals(&id).drain(..0) {",
        "selection",
    ),
    Fault(
        "claim that a property has one value is not selected",
        "src/select/lookup.rs",
        "        for id in self.index.single(spot.property) {",
        "        for id in self.index.single(spot.property).iter().take(0) {",
        "selection",
    ),
    Fault(
        "contradicting claims are not selected",
        "src/select/conflicts.rs",
        "        if !self.index.disputable(fact.property) {",
        "        if self.index.disputable(fact.property) {",
        "selection",
    ),
    Fault(
        "what rests on a member of a choice is not followed",
        "src/select/conflicts.rs",
        "            if !self.contested.insert(id.clone()) {",
        "            if self.contested.insert(id.clone()) {",
        "selection",
    ),
    Fault(
        "statements about a second name are not selected",
        "src/select/names.rs",
        "                self.load(&spot, Some(&moved), accepts);",
        "",
        "selection",
    ),
    Fault(
        "claim that things differ is not followed",
        "src/select/conflicts.rs",
        "        if !self.told_apart.insert(leader.clone()) {",
        "        if self.told_apart.insert(leader.clone()) {",
        "selection",
    ),
    Fault(
        "rule forgets which name it used",
        "src/select/conditions.rs",
        "                    row.insert(name, key.clone());\n                }\n            }\n",
        "                }\n            }\n",
        "selection",
    ),
    Fault(
        "wider contexts are not considered",
        "src/select/names.rs",
        "in self.state.widening(context) {",
        "in self.state.widening(context).take(1) {",
        "selection",
    ),
    Fault(
        "selection reads more in a larger collection",
        "src/select/conditions.rs",
        "                self.push_want(property, false, subject.as_ref(), None, task.accepts);\n"
        "                self.next(",
        "                self.push_want(property, false, None, None, task.accepts);\n"
        "                self.next(",
        "selection",
    ),
    Fault(
        "a unit with two names is overlooked",
        "src/select/conditions.rs",
        "                    (named || self.unify(",
        "                    (named && false || self.unify(",
        "rules",
    ),
    Fault(
        "a chain of claims is followed on the stack",
        "src/select/names.rs",
        "            self.queue.push(Step::Pick(claim, accepts));",
        "            self.pick(claim, accepts);",
        "selection",
    ),
    Fault(
        "properties within a count are not indexed",
        "src/index.rs",
        "            Condition::Count { of, .. } => found.extend(needed(of)),",
        "            Condition::Count { .. } => {}",
        "lib",
    ),
    Fault(
        "the search does not say what it did before it gave up",
        "src/select.rs",
        "                steps: search.steps,\n                ..Self::everything(search.view)",
        "                ..Self::everything(search.view)",
        "lib",
    ),
    # The file
    Fault(
        "frame is not synchronised",
        "src/log.rs",
        "        self.disk.write_at(self.newest.end, &bytes)?;\n        self.disk.sync()?;",
        "        self.disk.write_at(self.newest.end, &bytes)?;",
        "log",
    ),
    Fault(
        "header is not synchronised",
        "src/log.rs",
        "&next.header())?;\n        self.disk.sync()?;",
        "&next.header())?;",
        "log",
    ),
    Fault(
        "newest header is not written again",
        "src/log.rs",
        "            disk.write_at(at.slot() * BLOCK, &at.header())?;",
        "            {}",
        "log",
    ),
    Fault(
        "headers of a new file are not written again",
        "src/log.rs",
        "            disk.write_at(0, &[at.header(), at.header()].concat())?;\n        } else {",
        "        } else {",
        "log",
    ),
    Fault(
        "newest header is written again but not synchronised",
        "src/log.rs",
        "        disk.sync()?;\n        Ok(Self {\n            disk,\n            newest: at,",
        "        Ok(Self {\n            disk,\n            newest: at,",
        "log",
    ),
    Fault(
        "header is written before its frame",
        "src/log.rs",
        "        let (bytes, last) = self.newest.frame(frame);\n",
        "        let (bytes, last) = self.newest.frame(frame);\n"
        "        let early = Mark {\n"
        "            revision: self.newest.revision + 1,\n"
        "            end: self.newest.end + bytes.len() as u64,\n"
        "            last,\n        };\n"
        "        self.disk.write_at(early.slot() * BLOCK, &early.header())?;\n",
        "log",
    ),
    Fault(
        "newest header is overwritten",
        "src/log.rs",
        "        self.revision % 2",
        "        self.revision % 1",
        "log",
    ),
    Fault(
        "log goes on after a failure",
        "src/log.rs",
        "        self.uncertain = true;",
        "        self.uncertain = false;",
        "log",
    ),
    Fault(
        "rest of an unconfirmed commit counts",
        "src/log.rs",
        "        if older.is_none() {\n            at = match",
        "        if older.is_none() || disk.length()? > at.end {\n            at = match",
        "log",
    ),
    Fault(
        "content of a frame is not checked",
        "src/log.rs",
        "    if expected != bytes {",
        "    if expected.len() != bytes.len() {",
        "log",
    ),
    Fault(
        "file is not locked",
        "src/log.rs",
        "        Err(TryLockError::WouldBlock) => Err(StoreError::Locked),",
        "        Err(TryLockError::WouldBlock) => Ok(file),",
        "store",
    ),
    Fault(
        "form of a record is not checked",
        "src/codec.rs",
        "        if again.bytes != bytes || again.names != from.names {",
        "        if false {",
        "store",
    ),
    Fault(
        "brackets are left out",
        "src/text.rs",
        "    if own < needed {",
        "    if own < needed && false {",
        "store",
    ),
]


def run_test(folder: Path, test: str) -> subprocess.CompletedProcess:
    # Each copy builds in its own folder, so that they do not wait for each other.
    environment = {**os.environ, "CARGO_TARGET_DIR": str(folder / "target")}
    which = ["--lib"] if test == "lib" else ["--test", test]
    command = ["cargo", "test", "--offline", *which]
    return subprocess.run(
        command,
        cwd=folder,
        env=environment,
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
        timeout=TIME_LIMIT,
        check=False,
    )


def try_fault(folder: Path, fault: Fault) -> str | None:
    """Return why the fault does not count as noticed, or None if a test failed."""
    path = folder / fault.file
    original = path.read_text(encoding="utf-8")
    if original.count(fault.code) != 1:
        return "the code to replace does not occur exactly once"
    path.write_text(original.replace(fault.code, fault.fault), encoding="utf-8")
    try:
        result = run_test(folder, fault.test)
    except subprocess.TimeoutExpired:
        # An endless evaluation is noticed too, but a named failure is clearer.
        return f"the test did not end within {TIME_LIMIT} seconds"
    finally:
        path.write_text(original, encoding="utf-8")
    if "error: could not compile" in result.stderr:
        return "it does not compile:\n" + result.stderr[-1500:]
    if result.returncode == 0:
        return f"no test in {fault.test} notices it"
    # A test that uses up the stack ends the whole program.
    if "has overflowed its stack" in result.stderr:
        return None
    if "test result: FAILED" not in result.stdout:
        return "the tests did not run:\n" + result.stderr[-1500:]
    return None


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("names", nargs="*", help="try only these faults")
    parser.add_argument("--jobs", type=int, default=min(4, os.cpu_count() or 1))
    arguments = parser.parse_args()
    unknown = set(arguments.names) - {fault.name for fault in FAULTS}
    if unknown:
        parser.error(f"there is no fault named {', '.join(sorted(unknown))}")
    chosen = [
        one for one in FAULTS if not arguments.names or one.name in arguments.names
    ]

    failed = 0
    with tempfile.TemporaryDirectory() as temporary:
        folders: Queue[Path] = Queue()
        for number in range(min(arguments.jobs, len(chosen))):
            folder = Path(temporary) / str(number)
            for name in COPIED:
                shutil.copytree(ROOT / name, folder / name)
            for name in FILES:
                shutil.copy2(ROOT / name, folder / name)
            folders.put(folder)

        def attempt(fault: Fault) -> str | None:
            folder = folders.get()
            try:
                return try_fault(folder, fault)
            finally:
                folders.put(folder)

        with ThreadPoolExecutor(arguments.jobs) as pool:
            for fault, problem in zip(chosen, pool.map(attempt, chosen), strict=True):
                print(f"{'FAIL' if problem else 'ok  '} {fault.name}", flush=True)
                if problem:
                    failed += 1
                    print(f"     {problem}")
    print(f"{len(chosen) - failed} of {len(chosen)} faults were noticed")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
