//! Expected applications follow from the listed edges and the two possible names.
use ivory_kleio::{
    evidence::{query, reproduce},
    revision,
    session::Session,
    store::Store,
    view::Perspective,
};
use serde_json::{Value, json};

fn session(text: &str) -> Session {
    let mut s = Session::new(Store::in_memory());
    s.append(
        &format!("on 2026-12-30\nagent Editor person \"Editor\"\n{text}\ncommit \"Record\""),
        0,
    )
    .unwrap();
    s
}

fn ask(s: &Session, q: &str) -> Value {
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
    let b = run(true);
    for field in ["outcomes", "contradiction_evidence", "contradictions"] {
        assert_eq!(a[field], b[field]);
    }
    reproduce(s.store(), &a).unwrap();
    a
}

#[test]
fn the_same_rule_cannot_switch_to_an_impossible_subject() {
    let text = r#"claim A by Editor assumed because "Source"
  a p b
  a cost 3..4
  a fixed 3
claim B by Editor given A because "Narrowed reading"
  a cost 4
  z p b
  z cost 5
  z fixed 5
claim C by Editor assumed because "Check the lower bound"
  single cost
  not ?x p b if ?x cost ?k, ?x fixed from(?k)"#;
    let q = "find ?v where ?x p ?v";
    let control = ask(&session(&text.replace("  z p b\n", "")), q);
    assert_eq!(control["contradictions"], json!([]));
    for path in [
        "a raw 4\n  a cost ?n if a raw ?n",
        "a raw 4\n  a tmp ?n if a raw ?n\n  a cost ?n if a tmp ?n",
    ] {
        let derived = text.replace("a cost 4", path).replace("  z p b\n", "");
        let mut s = session(&derived);
        let answer = ask(&s, q);
        assert_eq!(answer["contradictions"], json!([]));
        assert_eq!(answer["outcomes"][0]["findings"][0]["values"]["v"], "b");
        s.watch("q", q, Perspective::Open, Default::default(), None)
            .unwrap();
        s.append(
            "on 2026-12-30\nwithdraw B by Editor because \"Recheck\"\ncommit \"Withdraw\"",
            1,
        )
        .unwrap();
        assert_eq!(
            s.report("q").unwrap()["contradictions"],
            json!([["A", "C"]])
        );
        reproduce(s.store(), &answer).unwrap();
    }
    let a = ask(&session(text), q);
    assert_eq!(a["contradictions"], json!([["A", "B", "C"]]));
    assert_eq!(
        a["contradiction_evidence"][0]["witness"]["applications"],
        json!([{
 "at":["C",1],"subject":"z","property":"p","value":"b","denied":true,
 "bindings":{"x":"z","k":"5"},"within":[],"holds":"certain"}])
    );
}

#[test]
fn naming_the_conclusion_is_not_a_filter() {
    let run = |rule: &str| {
        let data = format!(
            "claim A by Editor assumed because \"Recursive\"\n  single n\n  a n 3\n  {rule}"
        );
        let a = ask(&session(&data), "whether a n 3");
        assert_eq!(a["contradictions"], json!([["A"]]));
        a["effort"]["steps"].as_u64().unwrap()
    };
    // Both rules already contradict the one recorded value at their first use.
    let inline = run("a n ?n + 1 if a n ?n, ?n <= 4");
    let named = run("a n ?next if a n ?n, ?n <= 4, ?next := ?n + 1");
    assert_eq!(inline, 2);
    assert_eq!(named, inline);
}

#[test]
fn a_cycle_keeps_two_distinct_uses_of_one_rule() {
    let s = session(
        r#"context c "Register"
claim R by Editor assumed because "Recorded path"
  a reaches b within c
  b edge c
  c edge d
  d edge c
  a reaches ?y if a reaches ?x, ?x edge ?y"#,
    );
    let mut result = ask(&s, "whether a reaches d within c");
    let steps = &mut result["outcomes"][0]["findings"][0]["witnesses"][0]["applications"];
    let expected = |x: &str, y: &str| {
        json!({"at":["R",4],"bindings":{"x":x,"y":y},"within":["c"],
 "holds":"certain","subject":"a","property":"reaches","value":y,"denied":false})
    };
    assert_eq!(*steps, json!([expected("b", "c"), expected("c", "d")]));
    steps[1]["bindings"]["x"] = json!("b");
    assert!(reproduce(s.store(), &result).is_err());
}

#[test]
fn an_unused_binding_cannot_block_a_valid_reduction() {
    let text = r#"claim A by Editor assumed because "Source"
  x n 3
  a p 3
  a cost 3
  z cost 3..4
claim B by Editor assumed because "Other source"
  x n 4
  z cost 4
claim C by Editor assumed because "Checks"
  single n
  single cost
  not ?x p ?k if ?x cost ?k"#;
    for data in [
        text.to_string(),
        text.replace("  z cost 3..4\n", "")
            .replace("  z cost 4\n", ""),
    ] {
        let a = ask(&session(&data), "find ?v where ?s p ?v");
        assert_eq!(a["contradictions"], json!([["A", "C"]]));
        assert_eq!(
            a["contradiction_evidence"][0]["witness"]["applications"][0]["bindings"],
            json!({"x":"a","k":"3"})
        );
    }
}

#[test]
fn older_refusals_were_grouped_before_bindings_were_distinguished() {
    let s = session(
        r#"claim R by Editor assumed because "Two names"
  distinct a, b
  complete root skip ?v
  i in page
  j in page
  distinct i, j
  i cost 1
  j cost 2
  i denotes p if not ?x is ?y, not root skip ?x
  j denotes p
claim X by Editor assumed because "Omit the first"
  root skip a
claim Y by Editor assumed because "Omit the second"
  root skip b
choice Options by Editor one of X, Y because "Alternatives""#,
    );
    let mut old: Value = serde_json::from_str(include_str!("fixtures/refusal-v7.json")).unwrap();
    assert_eq!(old["outcomes"].as_array().unwrap().len(), 1);
    let current = ask(
        &s,
        "find ?n where ?n := sum ?i cost of (?i in page) once per denotes",
    );
    assert_eq!(current["outcomes"].as_array().unwrap().len(), 2);
    for (branch, x) in current["outcomes"]
        .as_array()
        .unwrap()
        .iter()
        .zip(["b", "a"])
    {
        let w = &branch["refusal"]["causes"][0]["witnesses"][0];
        assert_eq!(w["applications"][0]["bindings"]["x"], x);
    }
    reproduce(s.store(), &old).unwrap();
    old["outcomes"][0]["refusal"]["causes"][0]["items"] = json!(["i", "i"]);
    assert!(reproduce(s.store(), &old).is_err());
}

const NAMES: &str = r#"claim R by Editor assumed because "Two names"
  distinct a, b
  complete root skip ?v
  root tag ok
  root ok yes if not ?x is ?y, not root skip ?x
claim X by Editor assumed because "Omit the first"
  root skip a"#;
const RULE: &str = "whether root ok yes";
const DIRECT: &str = "find ?v where not ?x is ?y, not root skip ?x, root tag ?v";

#[test]
fn branch_bindings_survive_projection_and_revision() {
    let choices = format!(
        "{NAMES}\nclaim Y by Editor assumed because \"Omit the second\"\n  root skip b\nchoice Options by Editor one of X, Y because \"Alternatives\""
    );
    for q in [RULE, DIRECT] {
        let result = ask(&session(&choices), q);
        let f = &result["outcomes"][0]["findings"][0];
        for (i, (x, y)) in [("b", "a"), ("a", "b")].into_iter().enumerate() {
            let w = &f["by_combination"][i]["witnesses"][0];
            assert_eq!(
                w["claims"],
                if q == RULE {
                    json!([["R", 0], ["R", 1], ["R", 3]])
                } else {
                    json!([["R", 0], ["R", 1], ["R", 2]])
                },
                "{result}"
            );
            let app = &w["applications"][0];
            if q == RULE {
                assert_eq!(app["at"], json!(["R", 3]));
                assert_eq!(app["bindings"], json!({"x":x,"y":y}));
            } else {
                assert_eq!(
                    *app,
                    json!({"at":"question","bindings":{"x":x,"y":y,"v":"ok"},"within":[],"holds":"certain"})
                );
            }
        }
        let mut s = session(NAMES);
        s.watch("q", q, Perspective::Open, Default::default(), None)
            .unwrap();
        let change=s.append("on 2026-12-30\nwithdraw X by Editor because \"Correction\"\nclaim Y by Editor assumed because \"Other omission\"\n  root skip b\ncommit \"Correct\"",1).unwrap();
        let delta = revision::compare(s.store(), 1, 2, &Perspective::Open, q).unwrap();
        for k in ["findings", "supports"] {
            assert_eq!(delta["changes"][k], false);
        }
        assert_eq!(delta["changes"]["witnesses"], true);
        assert_eq!(change["changed"], json!(["q"]));
        assert_eq!(
            s.report("q").unwrap()["outcomes"][0]["findings"][0]["witnesses"][0]["applications"][0]
                ["bindings"]["x"],
            "a"
        );
    }
}
