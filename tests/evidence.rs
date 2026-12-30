//! Expectations concern the evidence a reader can recover from the report alone.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use ivory_kleio::answer::ask;
use ivory_kleio::evidence::{query as explain, reproduce};
use ivory_kleio::record::Id;
use ivory_kleio::script;
use ivory_kleio::store::Store;
use ivory_kleio::text::{parse_question, show_answer, show_found, show_gap};
use ivory_kleio::view::{Perspective, View};
use serde_json::{Value, json};

const START: &str = r#"
on 2026-12-27
agent A person "Scholar A"
agent M machine "Program"
source S synthetic "Register"
  t "line 1" wording "  Wording, kept "
source Other synthetic "Unrelated"
  other "line 2" feature "Other feature"
claim Unrelated by A from other because "another entry"
  elsewhere member guild
"#;

const CHAIN: &str = r#"
claim Reading by M from t because "transcription"
  entry reads master
claim Link by M given Reading because "identified the person"
  weber rank master
claim Rule by A assumed because "masters are members"
  ?x member guild if ?x rank master
"#;

fn evidence(records: &str, question: &str, viewer: Option<&str>, without: &[&str]) -> Value {
    let mut store = Store::in_memory();
    script::parse(&format!("{START}{records}\ncommit \"all\"\n"))
        .unwrap()
        .store(&mut store)
        .unwrap();
    let perspective = viewer.map_or(Perspective::Open, |id| Perspective::AdoptedBy(id.into()));
    let excluded = without.iter().map(|id| (*id).into()).collect();
    let result = explain(
        &store,
        store.revision(),
        &perspective,
        &excluded,
        question,
        false,
        None,
    )
    .unwrap();
    reproduce(&store, &result).unwrap();
    result
}

#[test]
fn each_ground_has_its_own_path_to_the_source() {
    let records = format!(
        r#"{CHAIN}
claim Direct by A from t because "direct reading"
  weber member guild
"#
    );
    let result = evidence(&records, "find ?g where weber member ?g", None, &[]);
    let finding = &result["outcomes"][0]["findings"][0];
    assert_eq!(finding["values"]["g"], "guild");
    assert_eq!(
        finding["grounds"],
        json!([["Direct"], ["Link", "Reading", "Rule"]])
    );
    assert_eq!(finding["grounds_truncated"], false);
    let records = &result["interpretations"];
    assert_eq!(records["Link"]["premises"], json!(["Reading"]));
    assert_eq!(records["Reading"]["traces"], json!(["t"]));
    assert_eq!(records["Reading"]["agent"], "M");
    assert_eq!(result["agents"]["M"]["kind"], "machine");
    assert_eq!(result["agents"]["A"]["kind"], "person");
    assert_eq!(records["Rule"]["assumed"], true);
    assert_eq!(records["Rule"]["claims"][0]["kind"], "rule");
    assert_eq!(result["traces"]["t"]["content"], "  Wording, kept ");
    assert_eq!(result["traces"]["t"]["source"], "S");
    assert_eq!(result["sources"]["S"]["origin"], "synthetic");
    assert!(!result.to_string().contains("Unrelated"));
}

#[test]
fn withdrawal_and_personal_adoption_have_different_effects() {
    let records = format!(
        r#"{CHAIN}
adopt Reading by A because "checked"
adopt Link by A because "checked"
adopt Rule by A because "own rule"
withdraw Reading by M because "misread"
"#
    );
    let q = "whether weber member guild";
    let open = evidence(&records, q, None, &[]);
    assert_eq!(open["outcomes"][0]["findings"], json!([]));
    assert_eq!(open["relevant"], json!([]));
    assert_eq!(open["search"]["candidate_rules"], json!(["Rule"]));
    assert_eq!(
        open["interpretations"]["Link"]["exclusion"]["premise"],
        "Reading"
    );
    assert_eq!(
        open["interpretations"]["Reading"]["exclusion"]["kind"],
        "withdrawn"
    );
    assert_eq!(open["decisions"][3]["grounds"], "misread");
    assert_eq!(open["decisions"][3]["verdict"], "withdraw");
    let personal = evidence(&records, q, Some("A"), &[]);
    assert_eq!(personal["view"]["agent"], "A");
    assert_eq!(
        personal["outcomes"][0]["findings"][0]["grounds"],
        json!([["Link", "Reading", "Rule"]])
    );
    assert_eq!(
        personal["interpretations"]["Reading"]["exclusion"],
        Value::Null
    );
    let aside = evidence(&records, q, Some("A"), &["Reading"]);
    assert_eq!(aside["view"]["without"], json!(["Reading"]));
    assert_eq!(
        aside["interpretations"]["Reading"]["exclusion"]["kind"],
        "set_aside"
    );
    assert_eq!(aside["outcomes"][0]["findings"], json!([]));
}

#[test]
fn grouped_readings_keep_their_alternatives_and_each_ground() {
    let records = r#"
claim First by M from t because "one reading"
  a p b
claim Second by M from t because "another reading"
  a p b
choice Two by A one of First, Second because "only one"
"#;
    let result = evidence(records, "whether a p b", None, &[]);
    let outcome = &result["outcomes"][0];
    assert_eq!(outcome["under"], json!([[]]));
    assert_eq!(
        outcome["combinations"],
        json!([[{"member":"First"}],[{"member":"Second"}]])
    );
    assert_eq!(
        outcome["findings"][0]["grounds"],
        json!([["First"], ["Second"]])
    );
    assert_eq!(
        outcome["findings"][0]["by_combination"],
        json!([
            {"grounds":[["First"]], "grounds_truncated":false,
             "witnesses":[{"claims":[["First",0]],"reported":[]}]},
            {"grounds":[["Second"]], "grounds_truncated":false,
             "witnesses":[{"claims":[["Second",0]],"reported":[]}]}
        ])
    );
    assert_eq!(result["alternatives"]["Two"]["exhaustive"], true);
    let released = evidence(
        &format!("{records}release Two by A because \"compatible\""),
        "whether a p b",
        None,
        &[],
    );
    assert_eq!(released["alternatives"]["Two"]["binds"], false);
    assert_eq!(released["releases"][0]["grounds"], "compatible");
}

#[test]
fn contradictory_combinations_and_missing_evidence_are_distinct() {
    let records = r#"
claim First by M from t because "one reading"
  weber member guild
claim Second by A from t because "another reading"
  not weber member guild
"#;
    let result = evidence(records, "whether weber member guild", None, &[]);
    assert_eq!(result["outcomes"], json!([]));
    assert_eq!(result["contradictions"], json!([["First", "Second"]]));
    let gap = evidence(
        "",
        "find ?n where ?n := count ?x of (?x member guild)",
        Some("A"),
        &[],
    );
    assert_eq!(gap["outcomes"][0]["gaps"][0]["kind"], "nothing_found");
    assert_eq!(gap["contradictions"], json!([]));
    assert_eq!(gap["operations"], json!(["count", "statement"]));
}

#[test]
fn a_limit_on_the_number_of_grounds_is_visible() {
    let records = (0..33)
        .map(|id| format!("claim R{id} by M from t because \"reading\"\n  a p b\n"))
        .collect::<String>();
    let result = evidence(&records, "whether a p b", None, &[]);
    let finding = &result["outcomes"][0]["findings"][0];
    assert_eq!(finding["grounds"].as_array().unwrap().len(), 32);
    assert_eq!(finding["grounds_truncated"], true);
    assert_eq!(result["relevant"].as_array().unwrap().len(), 33);
    // With mutually exclusive readings the summary is still cut, but each
    // combination has just one ground and its explanation is complete.
    let names = (0..33)
        .map(|id| format!("R{id}"))
        .collect::<Vec<_>>()
        .join(", ");
    let alternatives = format!("{records}choice One by A one of {names} because \"exclusive\"");
    let grouped = evidence(&alternatives, "whether a p b", None, &[]);
    let outcome = &grouped["outcomes"][0];
    let finding = &outcome["findings"][0];
    assert_eq!(finding["grounds_truncated"], true);
    let branches = finding["by_combination"].as_array().unwrap();
    assert_eq!(branches.len(), 33);
    for (index, branch) in branches.iter().enumerate() {
        let member = outcome["combinations"][index][0]["member"]
            .as_str()
            .unwrap();
        assert_eq!(branch["grounds"], json!([[member]]));
        assert_eq!(branch["grounds_truncated"], false);
        assert!(grouped["interpretations"][member].is_object());
    }
}

#[test]
fn malformed_question_text_cannot_supply_an_explanation() {
    let mut store = Store::in_memory();
    script::parse(&format!("{START}commit \"all\"\n"))
        .unwrap()
        .store(&mut store)
        .unwrap();
    let invalid = explain(
        &store,
        1,
        &Perspective::Open,
        &Default::default(),
        "find",
        false,
        None,
    )
    .unwrap();
    assert_eq!(invalid["refusal"]["kind"], "syntax");
    assert!(invalid.get("outcomes").is_none());
}

#[test]
fn nested_reported_content_and_broad_results_are_resolvable() {
    let records = (0..65)
        .map(|n| format!("reported R{n:02} a said b\n"))
        .collect::<String>();
    let all = evidence(&records, "find ?r, ?v where ?r reports_value ?v", None, &[]);
    assert_eq!(all["reported"].as_object().unwrap().len(), 65);
    let nested = format!(
        "{records}reported Speech a said R64\nclaim SpeechAct by A from t because \"recorded\"\n  a said Speech"
    );
    let result = evidence(&nested, "find ?what where a said ?what", None, &[]);
    assert_eq!(result["reported"]["Speech"]["text"], "a said R64");
    assert_eq!(result["reported"]["R64"]["text"], "a said b");
    assert_eq!(result["reported"].as_object().unwrap().len(), 2);
}

#[test]
fn a_rule_can_use_a_claim_and_its_premise_without_using_every_claim() {
    let records = r#"
claim Reading by M from t because "read line"
  entry value 3
  entry alternative 4
claim Convert by A given Reading because "calculate"
  ?x valued ?a * 240 if ?x unused ?a
  ?x valued ?a * 12 if ?x value ?a
"#;
    let result = evidence(records, "find ?n where entry valued ?n", None, &[]);
    let f = &result["outcomes"][0]["findings"][0];
    assert_eq!(f["values"]["n"], "36");
    assert_eq!(f["grounds"], json!([["Convert", "Reading"]]));
    assert_eq!(
        f["witnesses"],
        json!([{"claims":[["Convert",1],["Reading",0]],"reported":[],
        "applications":[{"at":["Convert",1],"subject":"entry","property":"valued","value":"36",
          "denied":false,"bindings":{"x":"entry","a":"3"},"within":[],"holds":"certain"}],
        "calculations":[{"at":["Convert",1],"operation":"multiply","operands":["3","12"],"result":"36"}]}])
    );
}

#[test]
fn calculated_rule_heads_and_nested_expressions_name_the_operations() {
    let records = "claim Read by A from t because \"reading\"\n  e paid 3\nclaim Rate by A assumed because \"test conversion\"\n  ?e worth ?n * 240 if ?e paid ?n";
    let result = evidence(records, "find ?n where e worth ?n, ?n + 1 > 0", None, &[]);
    assert_eq!(
        result["operations"],
        json!(["statement", "comparison", "add"])
    );
    assert_eq!(
        result["interpretations"]["Rate"]["claims"][0]["operations"],
        json!(["statement", "multiply"])
    );
}

#[test]
fn scope_and_reported_content_remain_distinct_from_grounds() {
    let records = r#"
context law "law"
context canon "canon law" in law
context ell "length"
context hidden "absent from the question"
reported Allegation a stole b
claim Measure by A from t because "recorded"
  a length 4 [ell] within law
"#;
    let scope = evidence(records, "find ?n where a length ?n within canon", None, &[]);
    assert_eq!(scope["contexts"]["canon"]["part_of"], "law");
    assert_eq!(scope["contexts"]["law"]["label"], "law");
    assert_eq!(scope["contexts"]["ell"]["label"], "length");
    assert!(scope["contexts"].get("hidden").is_none());
    assert_eq!(scope["reported"], json!({}));
    let result = evidence(
        records,
        "find ?v where Allegation reports_value ?v",
        None,
        &[],
    );
    assert_eq!(result["reported"]["Allegation"]["text"], "a stole b");
    assert_eq!(result["outcomes"][0]["findings"][0]["grounds"], json!([[]]));
    assert_eq!(result["interpretations"], json!({}));
}

#[test]
fn replacement_and_rejection_are_recorded_separately() {
    let records = r#"
claim Old by M from t because "reading"
  a p b
claim New by A from t replaces Old because "correction"
  a p c
adopt Old by A because "earlier reading"
reject New by A because "needs checking"
"#;
    let q = "find ?v where a p ?v";
    let open = evidence(records, q, None, &[]);
    assert_eq!(open["interpretations"]["Old"]["exclusion"]["by"], "New");
    assert_eq!(open["interpretations"]["New"]["supersedes"], "Old");
    assert_eq!(
        open["outcomes"][0]["findings"][0]["grounds"],
        json!([["New"]])
    );
    let personal = evidence(records, q, Some("A"), &[]);
    assert_eq!(
        personal["outcomes"][0]["findings"][0]["grounds"],
        json!([["Old"]])
    );
    assert_eq!(personal["decisions"][1]["verdict"], "reject");
}

#[test]
fn broad_search_context_is_bounded_even_when_no_claim_was_adopted() {
    let records: String = (0..100)
        .map(|id| format!("claim R{id} by M from t because \"reading\"\n  a p b\n"))
        .collect();
    let result = evidence(&records, "whether a p b", Some("A"), &[]);
    assert_eq!(result["search"]["candidates_truncated"], true);
    assert_eq!(result["interpretations"].as_object().unwrap().len(), 64);
    assert_eq!(result["relevant"], json!([]));
    assert_eq!(result["outcomes"][0]["findings"], json!([]));
}

fn check_witnesses(report: &Value, finding: &Value, at: &str) {
    let grounds = finding["grounds"].as_array().unwrap();
    let witnesses = finding["witnesses"].as_array().unwrap();
    assert_eq!(grounds.len(), witnesses.len(), "{at}");
    for (support, witness) in grounds.iter().zip(witnesses) {
        for inputs in std::iter::once(witness).chain(witness.get("qualified_by")) {
            for app in inputs["applications"].as_array().into_iter().flatten() {
                assert!(
                    app["bindings"].is_object() && app["within"].is_array(),
                    "{at}"
                );
                let pos = &app["at"];
                if pos == "question" {
                    assert!(app.get("subject").is_none(), "{at}");
                } else {
                    assert!(
                        inputs["claims"].as_array().unwrap().contains(pos),
                        "{at} {app}"
                    );
                    let record = &report["interpretations"][pos[0].as_str().unwrap()];
                    assert_eq!(
                        record["claims"][pos[1].as_u64().unwrap() as usize]["kind"],
                        "rule",
                        "{at}"
                    );
                    assert!(
                        app["subject"].is_string() && app["value"].is_string(),
                        "{at}"
                    );
                }
            }
            for position in inputs["claims"].as_array().unwrap() {
                let id = position[0].as_str().unwrap();
                let index = position[1].as_u64().unwrap() as usize;
                let record = &report["interpretations"][id];
                assert!(
                    record["claims"][index]["text"].is_string(),
                    "{at} {id} {index}"
                );
                assert!(record["exclusion"].is_null(), "{at} {id}");
                if inputs == witness {
                    assert!(
                        support.as_array().unwrap().contains(&position[0]),
                        "{at} {id}"
                    );
                }
            }
            for id in inputs["reported"].as_array().unwrap() {
                assert!(
                    report["reported"][id.as_str().unwrap()].is_object(),
                    "{at} {id}"
                );
            }
        }
    }
}

// The case suite checks the native answer against each written expectation.
// Here the contract is that the JSON preserves that answer at its own revision.
#[test]
fn all_case_reports_reproduce_at_their_recorded_revision() {
    let mut checked = 0;
    let mut refused = 0;
    for entry in fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("cases")).unwrap() {
        let file = entry.unwrap().path();
        if file.extension().is_none_or(|ext| ext != "ivory") {
            continue;
        }
        let text = fs::read_to_string(&file).unwrap();
        let script = script::parse(&text).unwrap();
        let mut store = Store::in_memory();
        script.store(&mut store).unwrap();
        for asked in script.questions {
            let revision = store
                .commits()
                .iter()
                .rposition(|c| c.note == asked.at)
                .unwrap()
                + 1;
            let state = store.at(revision).unwrap();
            let view = View::without(&state, &asked.perspective, &asked.without);
            let query = text
                .lines()
                .skip(asked.line)
                .map(str::trim)
                .take_while(|line| !line.starts_with("->"))
                .filter(|line| !line.starts_with('#'))
                .collect::<Vec<_>>()
                .join(" ");
            assert_eq!(parse_question(&query).unwrap(), asked.question);
            let at = format!("{}:{}", file.display(), asked.line);
            let data = explain(
                &store,
                revision,
                &asked.perspective,
                &asked.without,
                &query,
                false,
                None,
            )
            .unwrap();
            let saved = serde_json::from_slice(&serde_json::to_vec(&data).unwrap()).unwrap();
            reproduce(&store, &saved).unwrap_or_else(|error| panic!("{at}: {error}"));
            let answer = match ask(&view, &asked.question) {
                Ok(answer) => answer,
                Err(reason) => {
                    assert!(asked.expected[0].starts_with("refused:"));
                    assert_eq!(data["refusal"]["text"], reason.to_string());
                    assert!(data.get("outcomes").is_none());
                    refused += 1;
                    continue;
                }
            };
            assert_eq!(data["revision"], revision, "{at}");
            assert_eq!(data["text"], show_answer(&answer, true), "{at}");
            let parts = data["outcomes"].as_array().unwrap();
            assert_eq!(parts.len(), answer.outcomes.len(), "{at}");
            let sets = |set: &std::collections::BTreeSet<Id>| {
                set.iter().map(Id::to_string).collect::<Vec<_>>()
            };
            assert_eq!(data["relevant"], json!(sets(&answer.relevant)), "{at}");
            assert_eq!(
                data["contradictions"],
                json!(answer.conflicts.iter().map(sets).collect::<Vec<_>>()),
                "{at}"
            );
            let excluded = data.get("contradiction_evidence").and_then(Value::as_array);
            assert_eq!(excluded.is_some(), !answer.conflicts.is_empty(), "{at}");
            if let Some(proofs) = excluded {
                let mut covered = BTreeSet::new();
                for proof in proofs {
                    covered.insert(proof["grounds"].to_string());
                    check_witnesses(
                        &data,
                        &json!({
                            "grounds":[proof["grounds"]], "witnesses":[proof["witness"]]
                        }),
                        &at,
                    );
                }
                assert_eq!(
                    covered,
                    data["contradictions"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(Value::to_string)
                        .collect(),
                    "{at}"
                );
                let live: usize = answer.outcomes.iter().map(|o| o.combinations.len()).sum();
                assert_eq!(live + proofs.len(), answer.effort.combinations, "{at}");
            }
            for (part, native) in parts.iter().zip(&answer.outcomes) {
                let findings = part["findings"].as_array().unwrap();
                assert_eq!(findings.len(), native.found.len(), "{at}");
                for (index, (finding, (found, reasons))) in
                    findings.iter().zip(&native.found).enumerate()
                {
                    assert_eq!(finding["text"], show_found(found), "{at}");
                    check_witnesses(&data, finding, &at);
                    let branches = finding["by_combination"].as_array().unwrap();
                    let expected = if native.combinations.len() == 1 {
                        0
                    } else {
                        native.combinations.len()
                    };
                    assert_eq!(branches.len(), expected, "{at}");
                    for (c, branch) in branches.iter().enumerate() {
                        let reasons = &native.by_combination[c][index];
                        let grounds = reasons.supports().iter().map(sets).collect::<Vec<_>>();
                        assert_eq!(branch["grounds"], json!(grounds), "{at}");
                        check_witnesses(&data, branch, &at);
                    }
                    let ways = reasons.supports().iter().map(sets).collect::<Vec<_>>();
                    assert_eq!(finding["grounds"], json!(ways), "{at}");
                    for id in ways.iter().flatten() {
                        assert!(
                            data["interpretations"][id]["exclusion"].is_null(),
                            "{at} {id}"
                        );
                        assert!(data["interpretations"][id].is_object(), "{at} {id}");
                    }
                }
                let gaps = part["gaps"].as_array().unwrap();
                assert_eq!(gaps.len(), native.gaps.len(), "{at}");
                let subtotals = part.get("subtotals").and_then(Value::as_array);
                let mut covered = BTreeSet::new();
                if let Some(branches) = subtotals {
                    assert_eq!(branches.len(), native.combinations.len(), "{at}");
                    for branch in branches {
                        for proof in branch.as_array().unwrap() {
                            check_witnesses(&data, proof, &at);
                            let number = proof["sum"].as_str().unwrap();
                            let missing = proof["missing"].as_array().unwrap();
                            assert!(!missing.is_empty(), "{at}");
                            let index = gaps
                                .iter()
                                .position(|g| {
                                    g["kind"] == "incomplete"
                                        && g["sum"] == number
                                        && g["missing"] == proof["missing"]
                                })
                                .expect("no corresponding gap");
                            covered.insert(index);
                            for w in proof["witnesses"].as_array().unwrap() {
                                let step = w["calculations"].as_array().unwrap().last().unwrap();
                                assert_eq!(step["operation"], "subtotal", "{at}");
                                assert_eq!(step["result"], number, "{at}");
                                let items = step["items"].as_array().unwrap();
                                assert!(
                                    !items.is_empty() && items.iter().all(|i| !missing.contains(i)),
                                    "{at}"
                                );
                                assert_eq!(
                                    items.len(),
                                    step["operands"].as_array().unwrap().len(),
                                    "{at}"
                                );
                            }
                        }
                    }
                }
                for (i, gap) in gaps.iter().enumerate() {
                    assert_eq!(
                        covered.contains(&i),
                        gap["kind"] == "incomplete" && gap["sum"].is_string(),
                        "{at}"
                    );
                }
                for (gap, reason) in gaps.iter().zip(&native.gaps) {
                    assert_eq!(gap["text"], show_gap(reason), "{at}");
                }
            }
            for (id, record) in data["interpretations"].as_object().unwrap() {
                let original = state.interpretation(&Id::from(id.as_str())).unwrap();
                assert_eq!(record["agent"], original.agent.as_str(), "{at} {id}");
                assert!(
                    data["agents"][original.agent.as_str()].is_object(),
                    "{at} {id}"
                );
                assert_eq!(
                    record["premises"],
                    json!(sets(&original.premises)),
                    "{at} {id}"
                );
                assert_eq!(record["traces"], json!(sets(&original.traces)), "{at} {id}");
                for premise in &original.premises {
                    assert!(
                        data["interpretations"][premise.as_str()].is_object(),
                        "{at} {id}"
                    );
                }
                for trace in &original.traces {
                    let source = state.trace(trace).unwrap();
                    assert_eq!(
                        data["traces"][trace.as_str()]["content"],
                        source.content,
                        "{at} {trace}"
                    );
                    assert!(
                        data["sources"][source.source.as_str()].is_object(),
                        "{at} {trace}"
                    );
                }
            }
            checked += 1;
        }
    }
    assert!(checked > 0);
    eprintln!("Reproduced {checked} answers and {refused} refusals.");
}
