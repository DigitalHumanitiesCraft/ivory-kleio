//! Evidence for the combinations excluded before grouping the findings.
use ivory_kleio::{
    evidence::{query, reproduce},
    revision,
    session::Session,
    store::Store,
    view::Perspective,
};
use serde_json::{Value, json};

const QUESTION: &str = "find ?n where a cost ?n";
const SCOPES: &str = r#"on 2026-12-30
agent A person "Editor"
context law "Law"
context custom "Custom"
claim One by A assumed because "One value"
  single p
claim H by A assumed because "Law"
  a p 3 within law
claim J by A assumed because "Custom"
  a p 4 within custom
claim L by A assumed because "Both"
  a p 1..5 within law custom
commit "Compare""#;

#[test]
fn unknown_name_cannot_reconcile_two_distinct_targets() {
    let text = SCOPES
        .replace("a p 3", "a p u")
        .replace("a p 4", "a p v")
        .replace("a p 1..5", "a p w");
    let q = "find ?v where a p ?v";
    let mut s = session(&text);
    s.watch("q", q, Perspective::Open, Default::default(), None)
        .unwrap();
    assert_eq!(s.report("q").unwrap()["contradictions"], json!([]));
    let event=s.append("on 2026-12-30\nclaim Apart by A assumed because \"Distinct referents\"\n  distinct u, v\ncommit \"Check\"",1).unwrap();
    let a = ask(&s, q);
    assert_eq!(
        a["contradictions"],
        json!([["Apart", "H", "J", "L", "One"]])
    );
    assert_eq!(event["changed"], json!(["q"]));
    assert_eq!(a, s.report("q").unwrap());
    let proof = &a["contradiction_evidence"][0];
    assert_eq!(proof["kind"], "single_value");
    assert_eq!(
        proof["witness"]["claims"],
        json!([["Apart", 0], ["H", 0], ["J", 0], ["One", 0]])
    );
    assert_eq!(
        proof["witness"]["qualified_by"]["claims"],
        json!([["L", 0]])
    );
    s.append(
        "on 2026-12-30\nwithdraw L by A because \"Separate contexts\"\ncommit \"Separate\"",
        2,
    )
    .unwrap();
    assert_eq!(s.report("q").unwrap()["contradictions"], json!([]));
}

#[test]
fn a_rule_blocked_in_the_original_combination_cannot_explain_its_exclusion() {
    let text = r#"on 2026-12-30
agent Editor person "Editor"
context law "Law"
context custom "Custom"
claim A by Editor assumed because "Sources"
  a p b
  x n 3
  a u y within law
  a v t within custom
claim B by Editor assumed because "Other source"
  x n 4
  disjoint law, custom
claim C by Editor assumed because "Checks"
  single n
  not a p b if a u y, a v t
commit "Compare""#;
    for data in [
        text.to_owned(),
        text.replace(
            "  disjoint",
            "claim D by Editor assumed because \"Separate contexts\"\n  a p b\n  disjoint",
        ),
    ] {
        let a = ask(&session(&data), "whether a p b");
        let proof = &a["contradiction_evidence"][0];
        assert_eq!(proof["kind"], "single_value", "{proof}");
        assert_eq!(proof["grounds"], json!(["A", "B", "C"]));
        assert_eq!(
            proof["witness"]["claims"],
            json!([["A", 1], ["B", 0], ["C", 0]])
        );
    }
    let s = session(&text.replace("  x n 4\n", ""));
    let a = query(
        s.store(),
        1,
        &Perspective::Open,
        &Default::default(),
        "whether a p b",
        false,
        None,
    )
    .unwrap();
    assert_eq!(a["contradictions"], json!([]));
    assert_eq!(a["outcomes"][0]["findings"].as_array().unwrap().len(), 1);
}

#[test]
fn a_count_in_an_impossible_scope_cannot_establish_a_contradiction() {
    let s = session(
        r#"on 2026-12-30
agent A person "Editor"
context law "Law"
context custom "Custom"
claim Scope by A assumed because "Apart"
  disjoint law, custom
claim R by A assumed because "Records"
  distinct a, b
  a q yes within law
  b q yes within custom
  x n ?k if ?k := count ?i of (?i q yes)
  not x n 2
commit "Read""#,
    );
    for q in [
        "find ?k where x n ?k",
        "find ?k where ?k := count ?i of (?i q yes)",
    ] {
        let run = |whole| {
            query(
                s.store(),
                1,
                &Perspective::Open,
                &Default::default(),
                q,
                whole,
                None,
            )
            .unwrap()
        };
        let a = run(false);
        assert_eq!(a["contradictions"], json!([]), "{q} {a}");
        assert_eq!(a["outcomes"], run(true)["outcomes"]);
        let o = &a["outcomes"][0];
        if q == "find ?k where x n ?k" {
            assert_eq!(o["findings"].as_array().unwrap().len(), 1);
            assert_eq!(o["findings"][0]["denied"], true);
            assert_eq!(o["findings"][0]["values"]["k"], "2");
        } else {
            assert_eq!(o["findings"], json!([]));
        }
        assert_eq!(o["gaps"][0]["kind"], "disjoint_contexts", "{o}");
    }
}

#[test]
fn the_overlap_needed_for_a_conflict_must_survive_minimization() {
    let s = session(SCOPES);
    let q = "find ?v where a p ?v";
    let result = query(
        s.store(),
        1,
        &Perspective::Open,
        &Default::default(),
        q,
        false,
        None,
    )
    .unwrap();
    assert_eq!(result["contradictions"], json!([["H", "J", "L", "One"]]));
    let result = ask(&s, q);
    let w = &result["contradiction_evidence"][0]["witness"];
    assert_eq!(w["claims"], json!([["H", 0], ["J", 0], ["One", 0]]));
    assert_eq!(w["qualified_by"]["claims"], json!([["L", 0]]));
    for id in ["H", "J", "L", "One"] {
        let without = query(
            s.store(),
            1,
            &Perspective::Open,
            &[id.into()].into(),
            q,
            false,
            None,
        )
        .unwrap();
        assert_eq!(without["contradictions"], json!([]));
        if id == "L" {
            assert_eq!(
                without["outcomes"][0]["findings"].as_array().unwrap().len(),
                2
            );
        }
    }
}

#[test]
fn minimizing_the_set_can_change_the_kind_and_actual_claims() {
    let s = session(
        r#"on 2026-12-30
agent Editor person "Editor"
claim A by Editor assumed because "Source"
  a p b
  x n 3
claim B by Editor assumed because "Other source"
  x n 4
claim C by Editor assumed because "Checks"
  single n
  not a p b
commit "Compare""#,
    );
    let result = ask(&s, "whether a p b");
    assert_eq!(result["contradictions"], json!([["A", "C"]]));
    let proof = &result["contradiction_evidence"][0];
    assert_eq!(proof["kind"], "denial");
    assert_eq!(proof["witness"]["claims"], json!([["A", 0], ["C", 1]]));
}
const PRICE: &str = r#"on 2026-12-30
agent A person "Editor"
agent M machine "Reader"
source S synthetic "Register"
  t "entry" wording "cost 5"
reported Q2 a price 5
claim Read by M from t because "Extract the price"
  a listed yes
  a cost ?n * 2 if ?q reports_subject a, ?q reports_value ?n
claim Check by A from t because "Exclude one valuation"
  a marked yes
  not a cost 10
commit "Record"
"#;

fn session(text: &str) -> Session {
    let mut s = Session::new(Store::in_memory());
    s.append(text, 0).unwrap();
    s
}
fn ask(s: &Session, q: &str) -> Value {
    let a = both_modes(s, q);
    assert!(a["contradiction_evidence"].is_array(), "{a}");
    a
}

#[test]
fn same_contradiction_can_rest_on_a_different_statement() {
    let mut s = session(PRICE);
    let mut v4: Value =
        serde_json::from_str(include_str!("fixtures/contradiction-v4.json")).unwrap();
    let mut v5: Value =
        serde_json::from_str(include_str!("fixtures/contradiction-v5.json")).unwrap();
    let mut v6: Value =
        serde_json::from_str(include_str!("fixtures/contradiction-v6.json")).unwrap();
    let mut v7: Value =
        serde_json::from_str(include_str!("fixtures/contradiction-v7.json")).unwrap();
    reproduce(s.store(), &v7).unwrap();
    v7["contradiction_evidence"][0]["witness"]["applications"] = json!([]);
    assert!(reproduce(s.store(), &v7).is_err());
    reproduce(s.store(), &v6).unwrap();
    v6["interpretations"]["Read"]["recorded_at"]["position"] = json!(0);
    assert!(reproduce(s.store(), &v6).is_err());
    reproduce(s.store(), &v5).unwrap();
    v5["contradiction_evidence"][0]["witness"]["reported"] = json!([]);
    assert!(reproduce(s.store(), &v5).is_err());
    reproduce(s.store(), &v4).unwrap();
    v4["contradictions"][0] = json!(["Read"]);
    assert!(reproduce(s.store(), &v4).is_err());
    s.watch("q", QUESTION, Perspective::Open, Default::default(), None)
        .unwrap();
    let first = ask(&s, QUESTION);
    assert_eq!(first["version"], 8);
    assert_eq!(first["outcomes"], json!([]));
    let event = s
        .append("reported Q1 a price 5\ncommit \"Other statement\"", 1)
        .unwrap();
    assert_eq!(event["changed"], json!(["q"]));
    let next = ask(&s, QUESTION);
    assert_eq!(s.report("q").unwrap(), next);
    let delta = revision::compare(s.store(), 1, 2, &Perspective::Open, QUESTION).unwrap();
    assert_eq!(delta["changes"]["conflicts"], false);
    assert_eq!(delta["changes"]["witnesses"], true);
    for (mut a, id) in [(first, "Q2"), (next, "Q1")] {
        reproduce(s.store(), &a).unwrap();
        assert_eq!(a["contradictions"], json!([["Check", "Read"]]));
        assert_eq!(
            a["contradiction_evidence"],
            json!([{
                "combination":[],"grounds":["Check","Read"],"kind":"denial",
                "witness":{"claims":[["Check",1],["Read",1]],"reported":[id],
                  "applications":[{"at":["Read",1],"bindings":{"q":id,"n":"5"},"within":[],
                    "holds":"certain","subject":"a","property":"cost","value":"10","denied":false}],
                  "calculations":[{"at":["Read",1],"operation":"multiply","operands":["5","2"],"result":"10"}]}
            }])
        );
        assert_eq!(a["interpretations"]["Read"]["agent"], "M");
        assert_eq!(a["interpretations"]["Check"]["agent"], "A");
        assert_eq!(a["traces"]["t"]["content"], "cost 5");
        assert!(a["reported"][id].is_object());
        a["contradiction_evidence"][0]["witness"]["claims"][0][1] = json!(0);
        assert!(reproduce(s.store(), &a).is_err());
    }
}

#[test]
fn equal_conflict_sets_still_explain_each_excluded_combination() {
    let s = session(&PRICE.replace(
        "commit",
        r#"claim First by A assumed because "One"
  a cost 2
claim Other by A assumed because "Two"
  a cost 3
choice C by A one of First, Other because "Readings"
commit"#,
    ));
    let a = ask(&s, QUESTION);
    assert_eq!(a["contradictions"], json!([["Check", "Read"]]));
    let evidence = a["contradiction_evidence"].as_array().unwrap();
    assert_eq!(evidence.len(), 2);
    for (proof, id) in evidence.iter().zip(["First", "Other"]) {
        assert_eq!(proof["combination"], json!([{"member":id}]));
        assert_eq!(proof["grounds"], json!(["Check", "Read"]));
        assert_eq!(
            proof["witness"]["claims"],
            json!([["Check", 1], ["Read", 1]])
        );
    }
}

#[test]
fn excluded_branches_can_reach_the_same_denied_value_by_different_routes() {
    let s = session(
        r#"on 2026-12-30
agent A person "Editor"
reported Q e says 3
claim R by A assumed because "Alternative calculations"
  complete a q ?v
  a p ?n * 2 if not a q 1, Q reports_value ?n
  a p ?n + 3 if not a q 2, Q reports_value ?n
  not a p 6
claim X by A assumed because "First reading"
  a q 1
claim Y by A assumed because "Second reading"
  a q 2
choice C by A one of X, Y because "Readings"
commit "Read""#,
    );
    let a = ask(&s, "whether a p 6");
    assert_eq!(a["contradictions"], json!([["R"]]));
    let evidence = a["contradiction_evidence"].as_array().unwrap();
    assert_eq!(evidence.len(), 2);
    for (proof, (id, at, op, other)) in evidence
        .iter()
        .zip([("X", 2, "add", "3"), ("Y", 1, "multiply", "2")])
    {
        assert_eq!(proof["combination"], json!([{"member":id}]));
        let w = &proof["witness"];
        assert_eq!(w["claims"], json!([["R", 0], ["R", at], ["R", 3]]));
        assert_eq!(w["reported"], json!(["Q"]));
        assert_eq!(
            w["calculations"],
            json!([{"operation":op,"at":["R",at],"operands":["3",other],"result":"6"}])
        );
    }
}

#[test]
fn a_new_calculation_changes_the_derivation_of_an_existing_conflict() {
    let mut s = session(
        r#"on 2026-12-30
agent A person "Editor"
claim R by A assumed because "Two routes"
  a p ?n * 2 if Q reports_value ?n
  a p 6 if a seed v
  a seed v
  not a p 6
commit "Read""#,
    );
    let q = "whether a p 6";
    s.watch("q", q, Perspective::Open, Default::default(), None)
        .unwrap();
    let before = ask(&s, q);
    assert_eq!(
        before["contradiction_evidence"][0]["witness"]["claims"],
        json!([["R", 1], ["R", 2], ["R", 3]])
    );
    let event = s
        .append("reported Q e says 3\ncommit \"New input\"", 1)
        .unwrap();
    let after = ask(&s, q);
    assert_eq!(before["contradictions"], after["contradictions"]);
    assert_eq!(event["changed"], json!(["q"]));
    assert_eq!(s.report("q").unwrap(), after);
    let w = &after["contradiction_evidence"][0]["witness"];
    assert_eq!(w["claims"], json!([["R", 0], ["R", 3]]));
    assert_eq!(w["reported"], json!(["Q"]));
    assert_eq!(w["calculations"][0]["result"], "6");
}

#[test]
fn each_kind_of_conflict_needs_the_inputs_that_establish_it() {
    for (claims, kind, used) in [
        (
            "a is b\n  b is c\n  distinct a, c",
            "identity",
            json!([["R", 0], ["R", 1], ["R", 2]]),
        ),
        (
            "a p 3\n  a p 4\n  single p",
            "single_value",
            json!([["R", 0], ["R", 1], ["R", 2]]),
        ),
        (
            "a p absent not_applicable\n  a p 3",
            "not_applicable",
            json!([["R", 0], ["R", 1]]),
        ),
        (
            "a p 3\n  not a p 2..4",
            "denial",
            json!([["R", 0], ["R", 1]]),
        ),
    ] {
        let s = session(&format!(
            "on 2026-12-30\nagent A person \"Editor\"\nclaim R by A assumed because \"Check\"\n  a test b\n  {claims}\ncommit \"Read\""
        ));
        let a = ask(&s, "whether a test b");
        let proof = &a["contradiction_evidence"][0];
        assert_eq!(proof["kind"], kind, "{claims} {a}");
        let mut positions = used;
        for pair in positions.as_array_mut().unwrap() {
            pair[1] = json!(pair[1].as_u64().unwrap() + 1);
        }
        assert_eq!(proof["witness"]["claims"], positions, "{claims}");
    }
}

// The same entry can be cited in more than one context. A denial of a
// number tests whether the count was actually valid in the named context.
const COUNT: &str = "find ?k where x n ?k";
fn scoped_count(items: &str, filter: &str, denial: &str) -> String {
    format!(
        r#"on 2026-12-30
agent A person "Editor"
context law "Law"
context custom "Custom"
claim Scope by A assumed because "Separate"
  disjoint law, custom
{items}
claim Rule by A assumed because "Count"
  x n ?k if ?k := count ?i of ({filter})
claim Denial by A assumed because "Check"
  not x n {denial}
commit "Read""#
    )
}

fn both_modes(s: &Session, q: &str) -> Value {
    let run = |whole| {
        query(
            s.store(),
            s.revision(),
            &Perspective::Open,
            &Default::default(),
            q,
            whole,
            None,
        )
        .unwrap()
    };
    let a = run(false);
    let b = run(true);
    for field in [
        "outcomes",
        "contradictions",
        "contradiction_evidence",
        "relevant",
    ] {
        assert_eq!(a[field], b[field], "{field}");
    }
    reproduce(s.store(), &a).unwrap();
    a
}

#[test]
fn excluding_every_candidate_establishes_zero_only_in_its_scope() {
    for (item, filter) in [
        ("not a q yes within law", "?i q yes"),
        ("a amount 4 within law", "?i amount ?m, ?m > 5"),
    ] {
        let records = format!("claim Record by A assumed because \"Entry\"\n  {item}");
        let text = scoped_count(&records, filter, "0 within custom");
        let s = session(&text);
        for q in [
            COUNT.to_owned(),
            format!("find ?k where ?k := count ?i of ({filter})"),
        ] {
            let a = both_modes(&s, &q);
            assert_eq!(a["contradictions"], json!([]), "{q}");
            let rows = a["outcomes"][0]["findings"].as_array().unwrap();
            assert_eq!(rows.len(), if q == COUNT { 2 } else { 1 });
            let zero = rows.iter().find(|f| f["denied"] == false).unwrap();
            assert_eq!(zero["within"], json!(["law"]));
            assert_eq!(zero["values"]["k"], "0");
            assert_eq!(
                zero["grounds"],
                if q == COUNT {
                    json!([["Record", "Rule"]])
                } else {
                    json!([["Record"]])
                }
            );
        }
        let other = text.replace("0 within custom", "0 within law");
        let a = ask(&session(&other), COUNT);
        assert_eq!(a["contradictions"], json!([["Denial", "Record", "Rule"]]));
    }
    let no = "claim No by A assumed because \"Exclusions\"\n  not a q yes within law\n  not b q yes within custom";
    let text = scoped_count(no, "?i q yes", "0 within custom");
    let a = both_modes(&session(&text), COUNT);
    let o = &a["outcomes"][0];
    assert_eq!(o["gaps"][0]["kind"], "disjoint_contexts");
    assert_eq!(o["findings"][0]["denied"], true);
    let complete = text.replace(
        "claim Rule",
        "claim All by A assumed because \"All entries\"\n  complete ?i q yes\nclaim Rule",
    );
    let a = ask(&session(&complete), COUNT);
    assert_eq!(a["contradictions"], json!([["All", "Denial", "Rule"]]));
}

#[test]
fn a_rule_can_use_a_common_scope_even_when_no_single_entry_forces_it() {
    let text = r#"on 2026-12-30
agent A person "Editor"
context c1 "First"
context c2 "Second"
context c3 "Third"
claim Scope by A assumed because "Separate"
  disjoint c1, c2, c3
claim X by A assumed because "One"
  a q yes within c1
  a q yes within c2
claim Y by A assumed because "Another"
  b q yes within c2
  b q yes within c3
claim Rule by A assumed because "Count"
  distinct a, b
  x n ?k if ?k := count ?i of (?i q yes)
commit "Read""#;
    let s = session(text);
    for (q, scope) in [
        (COUNT, json!(["c2"])),
        ("find ?k where x n ?k within c2", json!([])),
    ] {
        let a = both_modes(&s, q);
        let row = &a["outcomes"][0]["findings"][0];
        assert_eq!(row["values"]["k"], "2", "{q}");
        assert_eq!(row["within"], scope);
        assert_eq!(
            row["witnesses"][0]["claims"],
            json!([["Rule", 0], ["Rule", 1], ["X", 1], ["Y", 0]])
        );
    }
}

#[test]
fn a_common_scope_survives_additional_proofs_and_reopening() {
    for n in [1, 31, 32, 33, 64] {
        let mut rows: Vec<_> = (0..n)
            .map(|i| {
                format!("claim Other{i:02} by A assumed because \"Other\"\n  a q yes within custom")
            })
            .collect();
        rows.push(
            "claim Distinct by A assumed because \"Two\"\n  distinct a, b\n  b q yes within law"
                .into(),
        );
        for context in ["custom", "zcustom"] {
            rows.reverse();
            let text = scoped_count(&rows.join("\n"), "?i q yes", "2 within law")
                .replace("custom", context);
            let dir = tempfile::tempdir().unwrap();
            let db = dir.path().join("counts");
            let mut s = Session::new(Store::create(&db).unwrap());
            s.append(&text, 0).unwrap();
            s.watch("q", COUNT, Perspective::Open, Default::default(), None)
                .unwrap();
            let initial = both_modes(&s, COUNT);
            assert_eq!(
                initial["outcomes"][0]["gaps"][0]["kind"],
                "disjoint_contexts"
            );
            let saved = s.checkpoint();
            let add = s.append("on 2026-12-30\nclaim Z by A assumed because \"Also under law\"\n  a q yes within law\ncommit \"Another proof\"",1).unwrap();
            assert_eq!(add["changed"], json!(["q"]));
            let proof = ask(&s, COUNT);
            assert_eq!(proof, s.report("q").unwrap());
            assert_eq!(
                proof["contradictions"],
                json!([["Denial", "Distinct", "Rule", "Z"]])
            );
            assert_eq!(
                proof["contradiction_evidence"][0]["witness"]["claims"],
                json!([
                    ["Denial", 0],
                    ["Distinct", 0],
                    ["Distinct", 1],
                    ["Rule", 0],
                    ["Z", 0]
                ])
            );
            let undo = s
                .append(
                    "on 2026-12-30\nwithdraw Z by A because \"Recheck\"\ncommit \"Withdraw\"",
                    2,
                )
                .unwrap();
            assert_eq!(undo["changed"], json!(["q"]));
            let last = both_modes(&s, COUNT);
            assert_eq!(last["outcomes"], initial["outcomes"]);
            assert_eq!(last, s.report("q").unwrap());
            drop(s);
            let mut resumed = Session::new(Store::open(&db).unwrap());
            assert_eq!(resumed.resume(saved).unwrap(), vec![add, undo]);
            assert_eq!(resumed.report_at("q", 1).unwrap(), initial);
            assert_eq!(resumed.report_at("q", 2).unwrap(), proof);
            assert_eq!(resumed.report("q").unwrap(), last);
        }
    }
}

#[test]
fn removing_a_range_constraint_cannot_enable_a_new_proof() {
    let text = r#"on 2026-12-30
agent A person "Editor"
claim Reading by A assumed because "Source"
  a p b
  x n 3
  y cost 3..4
  z fixed 3
claim Other by A assumed because "Other source"
  x n 4
  y cost 4
claim Check by A assumed because "Constraints"
  single n
  single cost
  not a p b if y cost ?k, z fixed from(?k)
commit "Compare""#;
    let q = "whether a p b";
    let a = ask(&session(text), q);
    assert_eq!(a["contradiction_evidence"][0]["kind"], "single_value");
    assert_eq!(a["contradictions"], json!([["Check", "Other", "Reading"]]));
    let b = both_modes(&session(&text.replace("  x n 4\n", "")), q);
    assert_eq!(b["contradictions"], json!([]));
    // Removing both constraints lets the lower bound reach 3.
    let c = ask(
        &session(&text.replace("  x n 4\n  y cost 4", "  y cost 3..4")),
        q,
    );
    assert_eq!(c["contradiction_evidence"][0]["kind"], "denial");
}

#[test]
fn scoped_exclusions_are_grounds_for_a_count() {
    let text = scoped_count("claim List by A assumed because \"List\"\n  complete ?i q yes\nclaim Item by A assumed because \"Outside\"\n  a q yes within custom","?i q yes","0 within law")
        .replace("x n ?k if","x n ?k within law if");
    let mut s = session(&text);
    s.watch("q", COUNT, Perspective::Open, Default::default(), None)
        .unwrap();
    let a = ask(&s, COUNT);
    assert_eq!(
        a["contradictions"],
        json!([["Denial", "Item", "List", "Rule", "Scope"]])
    );
    let event = s
        .append(
            "on 2026-12-30\nwithdraw Scope by A because \"Allow overlap\"\ncommit \"Recheck\"",
            1,
        )
        .unwrap();
    assert_eq!(event["changed"], json!(["q"]));
    let b = both_modes(&s, COUNT);
    assert_eq!(b["contradictions"], json!([]));
    assert!(
        b["outcomes"][0]["findings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f["values"]["k"] == "1")
    );
    assert_eq!(s.report("q").unwrap(), b);
}

#[test]
fn a_repeated_denial_cannot_narrow_a_general_zero() {
    let text = scoped_count(
        "claim General by A assumed because \"All\"\n  not a q yes\nclaim Extra by A assumed because \"Duplicate\"\n  not a q yes within law",
        "?i q yes",
        "0 within custom",
    );
    let a = ask(&session(&text), COUNT);
    assert_eq!(a["contradictions"], json!([["Denial", "General", "Rule"]]));
}

#[test]
fn alternative_scopes_cannot_hide_a_contradiction() {
    for (prefix, n) in [("", 1), ("not ", 0)] {
        let items = format!(
            "claim First by A assumed because \"First\"\n  {prefix}a q yes within custom\nclaim Second by A assumed because \"Second\"\n  {prefix}a q yes within law"
        );
        let text = scoped_count(&items, "?i q yes", &format!("{n} within law"));
        for name in ["custom", "zcustom"] {
            let a = ask(&session(&text.replace("custom", name)), COUNT);
            assert_eq!(a["contradictions"], json!([["Denial", "Rule", "Second"]]));
        }
    }
}

#[test]
fn identified_names_do_not_require_simultaneous_occurrence() {
    let text = scoped_count(
        "claim X by A assumed because \"First\"\n  a q yes within custom\nclaim Y by A assumed because \"Second\"\n  b q yes within law\nclaim Same by A assumed because \"Identify\"\n  a is b",
        "?i q yes",
        "3 within law",
    );
    let mut s = session(&text);
    let q = "find ?k where ?k := count ?i of (?i q yes)";
    let a = both_modes(&s, q);
    let o = &a["outcomes"][0];
    assert_eq!(o["gaps"], json!([]));
    let rows = o["findings"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    for (scope, id) in [("custom", "X"), ("law", "Y")] {
        assert!(
            rows.iter().any(|f| f["within"] == json!([scope])
                && f["values"]["k"] == "1"
                && f["grounds"] == json!([["Same", id]])),
            "{rows:?}"
        );
    }
    s.append(
        "on 2026-12-30\nwithdraw Same by A because \"Recheck\"\ncommit \"Review\"",
        1,
    )
    .unwrap();
    assert_eq!(
        both_modes(&s, q)["outcomes"][0]["gaps"][0]["kind"],
        "disjoint_contexts"
    );
}

#[test]
fn reducing_a_conflict_cannot_settle_a_disputed_date() {
    for competing in [r#"cal calendar "gregorian""#, r#"cal year_begins "03-25""#] {
        let text = format!(
            r#"on 2026-12-30
agent Editor person "Editor"
context cal "Style"
claim A by Editor assumed because "Source"
  a p b
  x n 3
  a date 1700-01-01 @cal
  cal calendar "julian"
  cal year_begins "01-01"
claim B by Editor assumed because "Other source"
  x n 4
  {competing}
claim C by Editor assumed because "Checks"
  single n
  not a p b if a date 1700-01-01 @cal
commit "Compare""#
        );
        let q = "whether a p b";
        let mut s = session(&text);
        s.watch("q", q, Perspective::Open, Default::default(), None)
            .unwrap();
        let a = ask(&s, q);
        let proof = &a["contradiction_evidence"][0];
        assert_eq!(proof["kind"], "single_value");
        assert_eq!(
            proof["witness"]["claims"],
            json!([["A", 1], ["B", 0], ["C", 0]])
        );
        let unchanged_date = both_modes(&session(&text.replace("  x n 4\n", "")), q);
        assert_eq!(unchanged_date["contradictions"], json!([]));
        assert_eq!(
            unchanged_date["outcomes"][0]["findings"][0]["denied"],
            false
        );
        let event = s
            .append(
                "on 2026-12-30\nwithdraw B by Editor because \"Reconsidered\"\ncommit \"Review\"",
                1,
            )
            .unwrap();
        assert_eq!(event["changed"], json!(["q"]));
        let b = ask(&s, q);
        assert_eq!(b, s.report("q").unwrap());
        assert_eq!(b["contradiction_evidence"][0]["kind"], "denial");
        assert_eq!(b["contradictions"], json!([["A", "C"]]));
        reproduce(s.store(), &a).unwrap();
    }
}
