//! Questions kept against the head of one open store. Only this owner can commit.
//! Earlier revisions remain available through the normal read-only store API.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::answer::{self, Answer, Question, Refusal};
use crate::record::{Claim, Id, Record, Term, units_of};
use crate::select::{Reads, Selection};
use crate::state::State;
use crate::store::Store;
use crate::text::parse_question;
use crate::view::{Choice, Perspective, View};
use crate::{evidence, log, revision, script};

pub struct Session {
    store: Store,
    questions: BTreeMap<String, Watch>,
}

/// Portable definitions only. The store is authoritative for both history and answers.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Checkpoint {
    version: u32,
    revision: usize,
    history: String,
    questions: Vec<Definition>,
    checksum: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Definition {
    name: String,
    question: String,
    #[serde(rename = "as")]
    viewer: Option<String>,
    without: Vec<String>,
    by: Option<String>,
}

impl Checkpoint {
    // CRCs detect accidental damage and wrong histories, never authorship.
    fn checksum(&self) -> String {
        let bytes =
            serde_json::to_vec(&(self.version, self.revision, &self.history, &self.questions))
                .expect("checkpoint fields have JSON representations");
        format!("{:016x}", log::checksum(&bytes))
    }

    fn history(store: &Store, revision: usize) -> Result<String, String> {
        let commits = store
            .commits()
            .get(..revision)
            .ok_or("missing checkpoint revision")?;
        Ok(format!(
            "{:016x}",
            log::checksum(script::write(commits).as_bytes())
        ))
    }
}

struct Watch {
    text: String,
    question: Question,
    perspective: Perspective,
    without: BTreeSet<Id>,
    by: Option<Id>,
    // No inputs while the question names something unknown or fails validation.
    inputs: Option<Inputs>,
    answer: Result<Answer, Refusal>,
}

struct Inputs {
    selection: Selection,
    reads: Reads,
    choices: Vec<Choice>,
    calendars: BTreeMap<Id, bool>,
}

impl Inputs {
    fn new(view: &View, question: &Question) -> Self {
        let (selection, reads) = Selection::tracked(view, question);
        Self {
            selection,
            reads,
            choices: Vec::new(),
            calendars: BTreeMap::new(),
        }
    }

    fn evaluate(
        &mut self,
        view: &View,
        question: &Question,
        reach: answer::Reach,
    ) -> Result<Answer, Refusal> {
        self.choices = reach.choices.clone();
        answer::exact(
            view,
            question,
            &self.selection,
            reach,
            &mut self.calendars,
            crate::evaluate::WitnessOrder::First,
        )
    }

    fn same_reports(&self, next: &Self, records: &[Record]) -> bool {
        self.selection.reported == next.selection.reported
            && (self.selection.reported.is_some()
                || !records.iter().any(|r| matches!(r, Record::Reported { .. })))
    }

    /// The records behind an existing id are immutable. Given the same selected
    /// ids, the evaluator reads the same facts in the same order. Open units
    /// range over all contexts. Fallback reads every reported statement.
    fn same_inputs(
        &self,
        next: &Self,
        view: &View,
        question: &Question,
        records: &[Record],
    ) -> bool {
        let a = &self.selection;
        let b = &next.selection;
        if a.usable != b.usable || a.choices != b.choices || !self.same_reports(next, records) {
            return false;
        }
        if records.iter().any(|r| matches!(r, Record::Context(_))) {
            let mut variable = false;
            let mut visit = |term: &Term| variable |= matches!(term, Term::Variable(_));
            units_of(&question.conditions, &mut visit);
            for item in view.state().in_order(&b.usable) {
                for claim in &item.claims {
                    if let Claim::Rule(rule) = claim {
                        units_of(&rule.conditions, &mut visit);
                    }
                }
            }
            if variable {
                return false;
            }
        }
        true
    }
}

enum Work {
    Reused,
    RefusalChanged,
    Searched { changed: bool },
    Evaluated { changed: bool, uncertain: bool },
}

fn truncated(a: &Answer) -> bool {
    a.outcomes.iter().any(|o| {
        o.found.iter().any(|(_, r)| r.truncated())
            || o.sum_refusal.values().any(|r| r.truncated())
            || o.subtotals
                .iter()
                .flat_map(|branch| branch.values())
                .any(|r| r.truncated())
            || o.by_combination.iter().flatten().any(|r| r.truncated())
    })
}

fn differs(left: &Result<Answer, Refusal>, right: &Result<Answer, Refusal>) -> bool {
    match (left, right) {
        (Ok(a), Ok(b)) => revision::differs(a, b),
        _ => left != right,
    }
}

impl Watch {
    fn new(
        state: &State,
        revision: usize,
        text: &str,
        perspective: Perspective,
        without: BTreeSet<Id>,
        by: Option<Id>,
    ) -> Result<Self, String> {
        if let Some(id) = &by
            && state.agent(id).is_none()
        {
            return Err(format!("no requesting agent {id} at revision {revision}"));
        }
        let question = parse_question(text)?;
        let view = View::without(state, &perspective, &without);
        let mut inputs = None;
        let answer = answer::check(&view, &question).and_then(|()| {
            let mut current = Inputs::new(&view, &question);
            let result = answer::reach(state, &current.selection, &question)
                .and_then(|r| current.evaluate(&view, &question, r));
            inputs = Some(current);
            result
        });
        Ok(Self {
            text: text.into(),
            question,
            perspective,
            without,
            by,
            inputs,
            answer,
        })
    }

    fn refresh(&mut self, state: &State, records: &[Record]) -> Work {
        let view = View::without(state, &self.perspective, &self.without);
        if let Err(reason) = answer::check(&view, &self.question) {
            if self.answer.as_ref().err() == Some(&reason) {
                return Work::Reused;
            }
            self.inputs = None;
            self.answer = Err(reason);
            return Work::RefusalChanged;
        }
        let mut next;
        let mut can_reuse_exact = false;
        if let Some(old) = &mut self.inputs {
            let gap_changed = self.answer.as_ref().is_ok_and(|a| {
                old.calendars.iter().any(|(style, seen)| {
                    answer::calendar_elsewhere(&view, &a.relevant, style) != *seen
                })
            });
            if !gap_changed
                && !records
                    .iter()
                    .any(|r| old.reads.touched(&old.selection, state, r))
            {
                return Work::Reused;
            }
            next = Inputs::new(&view, &self.question);
            if !gap_changed && old.same_inputs(&next, &view, &self.question, records) {
                // The first pass and the exact evaluations are unchanged, but
                // the cost of reaching those inputs can change.
                if let Ok(answer) = &mut self.answer {
                    answer.effort.search =
                        answer.effort.search - old.selection.steps + next.selection.steps;
                }
                next.calendars = std::mem::take(&mut old.calendars);
                next.choices = std::mem::take(&mut old.choices);
                self.inputs = Some(next);
                return Work::Searched { changed: false };
            }
            can_reuse_exact = !gap_changed && old.same_reports(&next, records);
        } else {
            next = Inputs::new(&view, &self.question);
        }
        // A newly disputable property can widen the search without adding a
        // single relevant interpretation. In that case even the grounds and
        // combinations are unchanged. Keep their exact evaluation.
        let reach = answer::reach(state, &next.selection, &self.question);
        if can_reuse_exact
            && let (Some(old), Ok(answer), Ok(reach)) = (&mut self.inputs, &mut self.answer, &reach)
            && answer.relevant == reach.relevant
            && old.choices == reach.choices
        {
            answer.effort.selected = next.selection.usable.len();
            answer.effort.search = reach.search;
            next.calendars = std::mem::take(&mut old.calendars);
            next.choices = std::mem::take(&mut old.choices);
            self.inputs = Some(next);
            return Work::Searched { changed: false };
        }
        let evaluated = reach.is_ok();
        let updated = reach.and_then(|r| next.evaluate(&view, &self.question, r));
        let changed = differs(&self.answer, &updated);
        let work = if evaluated {
            let uncertain =
                matches!((&self.answer,&updated), (Ok(a),Ok(b)) if truncated(a) || truncated(b));
            Work::Evaluated { changed, uncertain }
        } else {
            Work::Searched { changed }
        };
        self.answer = updated;
        self.inputs = Some(next);
        work
    }
}

impl Session {
    pub fn new(store: Store) -> Self {
        Self {
            store,
            questions: BTreeMap::new(),
        }
    }

    pub fn store(&self) -> &Store {
        &self.store
    }

    pub fn revision(&self) -> usize {
        self.store.revision()
    }

    /// A valid question can be refused now and become answerable later.
    pub fn watch(
        &mut self,
        name: &str,
        text: &str,
        perspective: Perspective,
        without: BTreeSet<Id>,
        by: Option<Id>,
    ) -> Result<(), String> {
        if name.trim().is_empty() || self.questions.contains_key(name) {
            return Err("use a new, non-empty question name".into());
        }
        let watch = Watch::new(
            self.store.state(),
            self.revision(),
            text,
            perspective,
            without,
            by,
        )?;
        self.questions.insert(name.into(), watch);
        Ok(())
    }

    pub fn checkpoint(&self) -> Checkpoint {
        let questions = self
            .questions
            .iter()
            .map(|(name, watch)| Definition {
                name: name.clone(),
                question: watch.text.clone(),
                viewer: match &watch.perspective {
                    Perspective::Open => None,
                    Perspective::AdoptedBy(id) => Some(id.to_string()),
                },
                without: watch.without.iter().map(Id::to_string).collect(),
                by: watch.by.as_ref().map(Id::to_string),
            })
            .collect();
        let mut saved = Checkpoint {
            version: 1,
            revision: self.revision(),
            history: Checkpoint::history(&self.store, self.revision()).expect("current revision"),
            questions,
            checksum: String::new(),
        };
        saved.checksum = saved.checksum();
        saved
    }

    /// Rebuild without applying a saved edit or trusting cached results.
    /// Return the individual changes even if the endpoints agree.
    pub fn resume(&mut self, saved: Checkpoint) -> Result<Vec<Value>, String> {
        if !self.questions.is_empty() {
            return Err("resume requires a session without registered questions".into());
        }
        if saved.version != 1 || saved.checksum() != saved.checksum {
            return Err("unsupported or damaged checkpoint".into());
        }
        let at = saved.revision;
        if saved.history != Checkpoint::history(&self.store, at)? {
            return Err("checkpoint belongs to a different history".into());
        }
        let earlier = (at < self.revision()).then(|| self.store.at(at).expect("checked revision"));
        let state = earlier.as_ref().unwrap_or_else(|| self.store.state());
        let mut questions = BTreeMap::new();
        for definition in saved.questions {
            let name = definition.name;
            if name.trim().is_empty() || questions.contains_key(&name) {
                return Err("duplicate or empty question name in checkpoint".into());
            }
            let watch = Watch::new(
                state,
                at,
                &definition.question,
                definition
                    .viewer
                    .map_or(Perspective::Open, |id| Perspective::AdoptedBy(id.into())),
                definition.without.into_iter().map(Id::from).collect(),
                definition.by.map(Id::from),
            )?;
            questions.insert(name, watch);
        }
        let mut events = Vec::new();
        if let Some(mut state) = earlier {
            for commit in &self.store.commits()[at..] {
                let current = if commit.revision == self.revision() {
                    self.store.state()
                } else {
                    for record in &commit.records {
                        state.apply(record.clone()).expect("confirmed record");
                    }
                    &state
                };
                events.push(Self::update(
                    &mut questions,
                    current,
                    commit.revision,
                    &commit.records,
                ));
            }
        }
        self.questions = questions;
        Ok(events)
    }

    /// Evaluate the registered request at another revision without advancing it.
    pub fn report_at(&self, name: &str, revision: usize) -> Result<Value, String> {
        let kept = self.questions.get(name).ok_or("no such question")?;
        evidence::query(
            &self.store,
            revision,
            &kept.perspective,
            &kept.without,
            &kept.text,
            false,
            kept.by.as_ref(),
        )
    }

    pub fn report(&self, name: &str) -> Result<Value, String> {
        let kept = self.questions.get(name).ok_or("no such question")?;
        let view = View::without(self.store.state(), &kept.perspective, &kept.without);
        evidence::render(
            &view,
            self.revision(),
            &kept.text,
            false,
            kept.by.as_ref(),
            kept.answer
                .as_ref()
                .map(|answer| (&kept.question, answer))
                .map_err(|error| (error.kind(), error.to_string())),
        )
    }

    pub fn forget(&mut self, name: &str) -> Result<(), String> {
        self.questions.remove(name).ok_or("no such question")?;
        Ok(())
    }

    /// Update only after the commit is confirmed. A refusal of a question is a
    /// result at the new revision, never a reason to roll back a sound commit.
    pub fn append(&mut self, text: &str, expected: usize) -> Result<Value, String> {
        let revision =
            revision::append(&mut self.store, text, expected).map_err(|e| e.to_string())?;
        let records = &self.store.commits()[revision - 1].records;
        Ok(Self::update(
            &mut self.questions,
            self.store.state(),
            revision,
            records,
        ))
    }

    fn update(
        questions: &mut BTreeMap<String, Watch>,
        state: &State,
        revision: usize,
        records: &[Record],
    ) -> Value {
        let mut reselected = Vec::new();
        let mut rechecked = Vec::new();
        let mut recomputed = Vec::new();
        let mut uncertain_grounds = Vec::new();
        let mut changed = Vec::new();
        for (name, kept) in questions {
            let differs = match kept.refresh(state, records) {
                Work::Reused => false,
                Work::RefusalChanged => {
                    rechecked.push(name);
                    true
                }
                Work::Searched { changed } => {
                    reselected.push(name);
                    changed
                }
                Work::Evaluated { changed, uncertain } => {
                    reselected.push(name);
                    recomputed.push(name);
                    if uncertain {
                        uncertain_grounds.push(name);
                    }
                    changed
                }
            };
            if differs {
                changed.push(name);
            }
        }
        json!({
            "revision":revision, "rechecked":rechecked, "reselected":reselected,
            "recomputed":recomputed, "changed":changed, "uncertain_grounds":uncertain_grounds
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::answer::EVALUATIONS;

    #[test]
    fn a_long_chain_can_be_refused_before_exact_evaluation() {
        let mut session = Session::new(Store::in_memory());
        session
            .watch(
                "chain",
                "find ?x where root ancestor ?x",
                Perspective::Open,
                BTreeSet::new(),
                None,
            )
            .unwrap();
        EVALUATIONS.set(0);
        let links = (0..501)
            .map(|i| format!("  n{i} parent n{}\n", i + 1))
            .collect::<String>();
        let edit = format!(
            r#"on 2026-12-30
agent A person "editor"
claim Kin by A assumed because "Ancestry"
  root ancestor n0
{links}  root ancestor ?z if root ancestor ?y, ?y parent ?z
commit "hypothesis""#
        );
        let event = session.append(&edit, 0).unwrap();
        assert_eq!(
            session.report("chain").unwrap()["refusal"]["kind"],
            "evaluation_limit"
        );
        assert_eq!(EVALUATIONS.get(), 0);
        assert_eq!(event["changed"], json!(["chain"]));
        assert_eq!(event["reselected"], json!(["chain"]));
        assert_eq!(event["recomputed"], json!([]));
    }

    #[test]
    fn count_evaluator_calls_independently_of_the_event() {
        let mut session = Session::new(Store::in_memory());
        session.append("on 2026-12-30\nagent A person \"editor\"\nclaim R by A assumed because \"trial\"\n  a p b\n  c q d\ncommit \"start\"",0).unwrap();
        EVALUATIONS.set(0);
        for (name, q) in [("p", "find ?v where a p ?v"), ("q", "find ?v where c q ?v")] {
            session
                .watch(name, q, Perspective::Open, BTreeSet::new(), None)
                .unwrap();
        }
        assert_eq!(EVALUATIONS.get(), 2);
        session.append("on 2026-12-30\nclaim T by A assumed because \"other subject\"\n  x p b\ncommit \"unrelated\"",1).unwrap();
        session.report("p").unwrap();
        session.report("q").unwrap();
        assert_eq!(EVALUATIONS.get(), 2);
        session.append("on 2026-12-30\nclaim S by A assumed because \"second ground\"\n  a p b\ncommit \"support\"",2).unwrap();
        assert_eq!(EVALUATIONS.get(), 3);
    }
}
