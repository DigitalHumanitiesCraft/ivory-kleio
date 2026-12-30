//! The rules of the kernel, each shown by the smallest example that would fail
//! without it. Expected answers stand in the scripts.

use ivory_kleio::script;

const START: &str = r#"
on 2026-12-27
agent A person "Scholar A"
agent B person "Scholar B"
agent M machine "Program"
context day "day"
context year "year"
context lb "pound"
context d "penny"
context law "law"
context canon "canon law" in law
context custom "custom"
context modern "Julian, 1 January"
context court "Julian, 25 March"
context xmas "Julian, 25 December"
context papal "Gregorian, 1 January"
source S synthetic "Source"
  t "line 1" wording "  Wording, kept "
"#;

/// Fails with the differences between expected and given answers.
#[track_caller]
fn holds(records: &str) {
    let text = format!("{START}{records}");
    let results = script::parse(&text).and_then(|script| script.check());
    let mut asked = 0;
    for result in results.unwrap_or_else(|error| panic!("{error}")) {
        asked += 1;
        let differences = result.differences.join("\n");
        assert!(
            differences.is_empty(),
            "{}\n{differences}\n{}",
            result.title,
            result.answer
        );
    }
    assert!(asked > 0, "nothing was asked");
}

#[track_caller]
fn refuses(records: &str, reason: &str) {
    let text = format!("{START}{records}\ncommit \"all\"\n");
    let error = script::parse(&text)
        .and_then(|script| script.check())
        .unwrap_err()
        .to_string();
    assert!(error.contains(reason), "{error}");
}

#[test]
fn records_must_be_complete_and_connected() {
    let claim = "claim R by A assumed because \"g\"\n";
    for (records, reason) in [
        (
            "claim R by A because \"g\"\n  a p b",
            "neither a trace nor a premise",
        ),
        (
            "claim R by A from nowhere because \"g\"\n  a p b",
            "trace nowhere does not exist",
        ),
        (
            "claim R by A given Q because \"g\"\n  a p b",
            "interpretation Q does not exist",
        ),
        (
            "claim R by X assumed because \"g\"\n  a p b",
            "agent X does not exist",
        ),
        (
            "claim R by A assumed because \" \"\n  a p b",
            "grounds must not be blank",
        ),
        ("claim R by A assumed because \"g\"", "nothing is claimed"),
        (
            "claim S by A assumed because \"g\"\n  a p b",
            "S already exists",
        ),
        (
            &format!("{claim}  a p 3 [ell]"),
            "context ell does not exist",
        ),
        (
            &format!("{claim}  a p b within ell"),
            "context ell does not exist",
        ),
        (&format!("{claim}  a p \"\""), "text is blank"),
        (
            &format!("{claim}  a p 5..3"),
            "a range ends before it begins",
        ),
        (&format!("{claim}  a p 1412-13 @modern"), "is no date"),
        (&format!("{claim}  a p 1412-04-31 @modern"), "is no date"),
        (&format!("{claim}  a p 1/0"), "is not a number"),
        (
            &format!("{claim}  a p ?x if a q b"),
            "?x is used before it has a value",
        ),
        (
            &format!("{claim}  a p b if ?x < 3"),
            "?x is used before it has a value",
        ),
        (&format!("{claim}  distinct a"), "expected"),
        (
            &format!("{claim}  a p b\nchoice C by A one of R because \"g\""),
            "at least two",
        ),
        (
            &format!("{claim}  a p b\nadopt R by M because \"g\""),
            "neither adopt nor reject",
        ),
        ("context x \"x\" in y", "context y does not exist"),
        (
            "on 2026-13-01\nclaim R by A assumed because \"g\"\n  a p b",
            "not a date of the form",
        ),
    ] {
        let reason = if reason == "expected" {
            "at least two"
        } else {
            reason
        };
        refuses(records, reason);
    }
}

#[test]
fn only_the_author_ends_a_contribution_or_a_person_for_a_machine() {
    let by = |author: &str, more: &str| {
        format!("claim R by {author} assumed because \"g\"\n  a p b\n{more}")
    };
    refuses(
        &by("A", "withdraw R by B because \"g\""),
        "B cannot withdraw",
    );
    refuses(
        &by("A", "withdraw R by M because \"g\""),
        "M cannot withdraw",
    );
    refuses(
        &by(
            "A",
            "claim Q by B assumed replaces R because \"g\"\n  a p c",
        ),
        "B cannot withdraw",
    );
    holds(&by(
        "M",
        r#"commit "before"
withdraw R by B because "a program proposed it"
commit "after"
ask "before" at "before"
  find ?x where a p ?x
  -> always: ?x = b
ask "after" at "after"
  find ?x where a p ?x
  -> always: nothing
"#,
    ));
}

#[test]
fn what_builds_on_a_withdrawn_interpretation_falls() {
    holds(
        r#"
claim R1 by A from t because "g"
  a p b
claim R2 by A given R1 because "g"
  a q c
claim R3 by A given R2 because "g"
  a r d
commit "before"
withdraw R1 by A because "g"
commit "after"
ask "before" at "before"
  find ?x where a r ?x
  -> always: ?x = d because R1 R2 R3
ask "after" at "after"
  find ?x where a r ?x
  -> always: nothing
"#,
    );
}

#[test]
fn of_a_chain_of_replacements_the_last_standing_one_holds() {
    holds(
        r#"
claim R1 by A from t because "g"
  a p one
claim R2 by A from t replaces R1 because "g"
  a p two
claim R3 by A from t replaces R2 because "g"
  a p three
commit "three"
withdraw R3 by A because "g"
commit "two"
withdraw R2 by A because "g"
commit "one"
ask "three" at "three"
  find ?x where a p ?x
  -> always: ?x = three
ask "two" at "two"
  find ?x where a p ?x
  -> always: ?x = two
ask "one" at "one"
  find ?x where a p ?x
  -> always: ?x = one
"#,
    );
    refuses(
        "claim R by A from t because \"g\"\n  a p b\nclaim Q by A given R replaces R because \"g\"\n  a p c",
        "Q replaces what it presupposes",
    );
}

#[test]
fn a_replacement_takes_the_place_of_a_member_in_a_choice() {
    holds(
        r#"
claim R1 by A from t because "g"
  a p one
claim R2 by B from t because "g"
  a p two
choice C by A one of R1, R2 because "g"
claim R3 by A from t replaces R1 because "g"
  a p three
commit "all"
ask "all" at "all"
  find ?x where a p ?x
  -> R3: ?x = three
  -> R2: ?x = two
"#,
    );
}

#[test]
fn a_view_contains_what_its_agent_adopted_last() {
    holds(
        r#"
claim R1 by A from t because "g"
  a p one
claim R2 by B from t because "g"
  a p two
choice C by A one of R1, R2 because "g"
adopt R1 by B because "g"
adopt R2 by B because "g"
reject R2 by B because "g"
withdraw R1 by A because "g"
commit "all"
ask "open" at "all"
  find ?x where a p ?x
  -> always: ?x = two
ask "B keeps what the author gave up" at "all" as B
  find ?x where a p ?x
  -> always: ?x = one
ask "A adopted nothing" at "all" as A
  find ?x where a p ?x
  -> always: nothing
"#,
    );
}

#[test]
fn exactly_one_differs_from_at_most_one() {
    let with = |kind: &str| {
        format!(
            r#"
claim R1 by A from t because "g"
  a p one
claim R2 by B from t because "g"
  a p two
choice C by A {kind} of R1, R2 because "g"
"#
        )
    };
    holds(&format!(
        r#"{}
claim R3 by A from t because "g"
  not a p one
commit "all"
ask "ruling out one leaves the other" at "all"
  find ?x where a p ?x
  -> always: ?x = two; not ?x = one
  -> contradiction: R1 R3
"#,
        with("one")
    ));
    holds(&format!(
        r#"{}
commit "all"
ask "none may hold" at "all"
  find ?x where a p ?x
  -> R1: ?x = one
  -> R2: ?x = two
  -> neither R1 R2: nothing
"#,
        with("at most one")
    ));
}

#[test]
fn a_released_choice_no_longer_separates() {
    holds(
        r#"
claim R1 by A from t because "g"
  a p one
claim R2 by B from t because "g"
  a p two
choice C by A one of R1, R2 because "g"
adopt R1 by B because "g"
adopt R2 by B because "g"
release C by B because "g"
commit "by another"
release C by A because "g"
commit "by its author"
ask "others keep it" at "by another"
  find ?x where a p ?x
  -> R1: ?x = one
  -> R2: ?x = two
ask "for B it is gone" at "by another" as B
  find ?x where a p ?x
  -> always: ?x = one; ?x = two
ask "gone for all" at "by its author"
  find ?x where a p ?x
  -> always: ?x = one; ?x = two
"#,
    );
}

#[test]
fn a_choice_below_another_only_counts_where_its_premise_holds() {
    holds(
        r#"
claim R1 by A from t because "g"
  a p one
claim R2 by B from t because "g"
  a p two
choice C by A one of R1, R2 because "g"
claim R3 by A given R1 because "g"
  a q three
claim R4 by A given R1 because "g"
  a q four
choice D by A one of R3, R4 because "g"
commit "all"
ask "both" at "all"
  find ?x where a q ?x
  -> R1 + R3: ?x = three
  -> R1 + R4: ?x = four
  -> R2: nothing
"#,
    );
}

#[test]
fn contradictions_name_the_smallest_set_and_stay_local() {
    holds(
        r#"
claim R1 by A from t because "g"
  a p b
  c p b
claim R2 by A from t because "g"
  not ?x p b if ?x q yes
claim R3 by A from t because "g"
  a q yes
claim R4 by A from t because "g"
  a r irrelevant
claim R5 by A from t because "g"
  other p b
commit "all"
ask "a" at "all"
  find ?x where a p ?x
  -> contradiction: R1 R2 R3
ask "unrelated" at "all"
  find ?x where a r ?x
  -> always: ?x = irrelevant
"#,
    );
}

/// A program must not answer from a premise that somebody disputes elsewhere
/// without saying so.
#[test]
fn a_conclusion_shows_that_its_premise_is_contradicted() {
    holds(
        r#"
claim R1 by A from t because "g"
  a p b
claim R2 by A assumed because "g"
  ?x q yes if ?x p b
claim R3 by B from t because "g"
  not a p b
commit "all"
ask "conclusion" at "all"
  whether a q yes
  -> contradiction: R1 R3
"#,
    );
}

/// Two scholars can disagree about what follows from a document without casting
/// doubt on the document.
#[test]
fn a_dispute_does_not_spoil_a_premise_both_sides_share() {
    holds(
        r#"
claim Minute by A from t because "g"
  meeting present mayor
claim Knew by A assumed because "g"
  ?x knew yes if meeting present ?x
claim Unaware by B assumed because "g"
  not ?x knew yes if meeting present ?x
commit "all"
ask "what both use" at "all"
  find ?x where meeting present ?x
  -> always: ?x = mayor because Minute
ask "what they disagree about" at "all"
  whether mayor knew yes
  -> contradiction: Knew Minute Unaware
"#,
    );
}

/// Claims of one interpretation stand and fall together, so a denial of one
/// affects the others.
#[test]
fn a_contradicted_interpretation_is_contradicted_as_a_whole() {
    holds(
        r#"
claim R1 by A from t because "g"
  a p b
  c n 5
claim R2 by A from t because "g"
  c n 7
claim R3 by A from t because "g"
  c n 1..9
  d p b
claim One by A assumed because "g"
  single n
commit "all"
ask "beside the disputed number" at "all"
  find ?x where a p ?x
  -> contradiction: One R1 R2
ask "agrees with both" at "all"
  find ?x where e p ?x
  -> refused: no record mentions e
"#,
    );
}

#[test]
fn statements_contradict_only_where_both_apply() {
    holds(
        r#"
claim R1 by A from t because "g"
  a p b within law
claim R2 by A from t because "g"
  not a p b within custom
claim R3 by A from t because "g"
  a q b within canon
claim R4 by A from t because "g"
  not a q b within law
commit "all"
ask "different contexts" at "all"
  find ?x where a p ?x
  -> always: ?x = b within law; not ?x = b within custom
ask "what holds in law also holds in canon law" at "all"
  find ?x where a q ?x
  -> contradiction: R3 R4
ask "in canon law" at "all"
  find ?x where a p ?x within canon
  -> always: ?x = b
ask "by custom" at "all"
  find ?x where a p ?x within custom
  -> always: not ?x = b
"#,
    );
}

#[test]
fn conclusions_keep_the_limits_of_what_they_rest_on() {
    holds(
        r#"
claim R1 by A from t because "g"
  a p b within law
  b p c within custom
claim R2 by A assumed because "g"
  ?x q ?z if ?x p ?y, ?y p ?z
  ?x r ?y if ?x p ?y within canon
commit "all"
ask "both limits" at "all"
  find ?x where a q ?x
  -> always: ?x = c within custom law
ask "the rule vouches for the transfer" at "all"
  find ?x where a r ?x
  -> always: ?x = b
"#,
    );
}

#[test]
fn silence_is_neither_no_nor_zero() {
    holds(
        r#"
claim R1 by A from t because "g"
  a p b
  c kept 0
commit "all"
ask "no statement" at "all"
  whether b p a
  -> always: nothing
ask "nothing to count" at "all"
  find ?n where ?n := count ?x of (?x p c)
  -> always: nothing
  -> gap: nothing was found to count or add
ask "an attested zero" at "all"
  find ?n where c kept ?n
  -> always: ?n = 0
ask "a name nobody mentioned" at "all"
  find ?n where zeidler kept ?n
  -> refused: no record mentions zeidler
"#,
    );
}

#[test]
fn ranges_of_a_single_valued_property_narrow_each_other() {
    holds(
        r#"
claim R1 by A from t because "g"
  a n 1..5 | 8..12
claim R2 by A from t because "g"
  a n 4..9
  b n 4..9
claim R3 by A from t because "g"
  a n 1..20
claim Loose by A from t because "g"
  c m 1..5
  c m 4..9
claim One by A assumed because "g"
  single n
commit "all"
ask "a" at "all"
  find ?x where a n ?x
  -> always: ?x = 4..5 | 8..9 because One R1 R2
ask "b" at "all"
  find ?x where b n ?x
  -> always: ?x = 4..9 because R2
ask "not declared as single" at "all"
  find ?x where c m ?x
  -> always: ?x = 1..5; ?x = 4..9
ask "comparisons" at "all"
  whether a n ?x, ?x > 9
  -> always: no
ask "possible" at "all"
  whether a n ?x, ?x > 8
  -> always: possibly
ask "certain" at "all"
  whether a n ?x, ?x >= 4
  -> always: yes
"#,
    );
}

#[test]
fn what_follows_only_for_some_numbers_is_possible() {
    holds(
        r#"
claim R1 by A from t because "g"
  a n 1..5
  b n 7
claim R2 by A assumed because "g"
  ?x size large if ?x n ?n, ?n > 3
  ?x q yes if ?x size large
commit "all"
ask "derived" at "all"
  find ?x where ?x q yes
  -> always: ?x = b; possibly ?x = a
"#,
    );
}

#[test]
fn identity_reaches_everything_and_ends_with_its_claim() {
    holds(
        r#"
claim R1 by A from t because "g"
  a is b
claim R2 by A from t because "g"
  c is b
claim R3 by A from t because "g"
  c n 3..5
  a n 5..9
  x likes a
claim One by A assumed because "g"
  single n
commit "one"
withdraw R2 by A because "g"
commit "two"
ask "through a chain" at "one"
  find ?n where a n ?n
  -> always: ?n = 5 because One R1 R2 R3
ask "in the value" at "one"
  whether x likes c
  -> always: yes because R1 R2 R3
ask "afterwards" at "two"
  find ?n where a n ?n
  -> always: ?n = 5..9
"#,
    );
    holds(
        r#"
claim R1 by A from t because "g"
  a is b
  b is c
claim R2 by A from t because "g"
  distinct a, x, c
commit "all"
ask "same and different" at "all"
  whether a is c
  -> contradiction: R1 R2
"#,
    );
}

#[test]
fn a_count_says_how_far_names_may_belong_to_one_thing() {
    holds(
        r#"
claim R1 by A from t because "g"
  a kind mill
  b kind mill
  c kind mill
commit "open"
claim R2 by A from t because "g"
  not a is b
commit "two differ"
claim R3 by A from t because "g"
  c is a
commit "settled"
ask "open" at "open"
  find ?n where ?n := count ?x of (?x kind mill)
  -> always: ?n = 1..3
ask "two differ" at "two differ"
  find ?n where ?n := count ?x of (?x kind mill)
  -> always: ?n = 2..3
ask "settled" at "settled"
  find ?n where ?n := count ?x of (?x kind mill)
  -> always: ?n = 2
"#,
    );
}

#[test]
fn a_sum_counts_nothing_twice_and_hides_nothing() {
    holds(
        r#"
claim R1 by A from t because "g"
  a part total
  b part total
  a price 3 [lb]
  b price 4 [lb]
commit "maybe one"
claim R2 by A from t because "g"
  not a is b
commit "two"
claim R3 by A from t because "g"
  c part total
  distinct a, b, c
commit "one without a price"
claim R4 by A from t because "g"
  c price 5 [d]
commit "another unit"
ask "maybe one" at "maybe one"
  find ?n where ?n := sum ?x price of (?x part total)
  -> always: nothing
  -> gap: a and b might be one thing
ask "two" at "two"
  find ?n where ?n := sum ?x price of (?x part total)
  -> always: ?n = 7 [lb]
ask "one without a price" at "one without a price"
  find ?n where ?n := sum ?x price of (?x part total)
  -> always: nothing
  -> gap: 7 [lb] without c
ask "another unit" at "another unit"
  find ?n where ?n := sum ?x price of (?x part total)
  -> always: nothing
  -> gap: incompatible units in sum: [d] [lb]
"#,
    );
}

#[test]
fn a_subtotal_requires_compatible_values_and_certain_membership_and_identity() {
    for (facts, expected) in [
        ("distinct a, b, c\n  a price 0 [lb]", "0 [lb] without b c"),
        (
            "distinct a, b, c\n  a price 5 [d]\n  b price 3 [lb]",
            "incompatible units in sum: [d] [lb]",
        ),
        (
            "distinct a, b, c\n  a price 3 [lb]\n  b price 5 [d]",
            "incompatible units in sum: [d] [lb]",
        ),
        (
            "distinct a, b, c\n  a price 3\n  b price 5 [d]",
            "incompatible units in sum: unitless [d]",
        ),
        (
            "a price 3 [lb]\n  b price 4 [lb]",
            "a and b might be one thing",
        ),
    ] {
        let text = format!(
            r#"{START}
claim R by A from t because "g"
  a part total
  b part total
  c part total
  {facts}
commit "prices"
ask "sum" at "prices"
  find ?n where ?n := sum ?x price of (?x part total)
  -> always: nothing
  -> gap: {expected}
"#
        );
        let result = script::parse(&text).unwrap().check().unwrap().remove(0);
        assert!(result.differences.is_empty(), "{}", result.answer);
        if !expected.contains("without") {
            assert!(!result.answer.contains(" without "), "{}", result.answer);
            assert!(
                result.answer.contains("no value for c"),
                "{}",
                result.answer
            );
        }
    }
}

#[test]
fn a_rule_may_use_a_count_but_not_its_own() {
    holds(
        r#"
claim R1 by A from t because "g"
  a kind mill
  b kind mill
  not a is b
  ?x mills ?n if ?x is_a village, ?n := count ?m of (?m kind ?k, ?k kind_of building)
  mill kind_of building
  v is_a village
  ?x rich yes if ?x mills ?n, ?n >= 2
commit "all"
ask "rich" at "all"
  find ?x where ?x rich yes
  -> always: ?x = v
"#,
    );
    holds(
        r#"
claim R1 by A from t because "g"
  a kind mill
  b kind mill if ?n := count ?m of (?m kind mill), ?n > 0
commit "all"
ask "circle" at "all"
  find ?x where ?x kind mill
  -> refused: a rule counts what depends on its own result
"#,
    );
    holds(
        r#"
claim R1 by A from t because "g"
  a n 1
  a n ?m + 1 if a n ?m
commit "all"
ask "endless" at "all"
  find ?x where a n ?x
  -> refused: the rules lead to ever new values or to too many
"#,
    );
}

#[test]
fn a_conclusion_cannot_become_its_own_evidence() {
    holds(
        r#"
claim R1 by A from t because "g"
  letter year y1468
claim R2 by A assumed because "g"
  hand year ?y if letter year ?y
  letter year ?y if hand year ?y
commit "before"
withdraw R1 by A because "g"
commit "after"
ask "one way only" at "before"
  find ?y where letter year ?y
  -> always: ?y = y1468 because R1
ask "nothing keeps itself up" at "after"
  find ?y where letter year ?y
  -> always: nothing
"#,
    );
}

#[test]
fn units_are_never_mixed() {
    holds(
        r#"
claim R1 by A from t because "g"
  a price 2 [lb]
  b price 480 [d]
  lb pence 240
claim R2 by A assumed because "g"
  ?x worth ?n * ?r [d] if ?x price ?n [?u], ?u pence ?r
commit "all"
ask "without a rate" at "all"
  whether a price ?x, b price ?y, ?x = ?y
  -> always: nothing
  -> gap: 2 [lb] and 480 [d] cannot be compared
ask "with a rate" at "all"
  whether a worth ?x, b price ?y, ?x = ?y
  -> always: yes
ask "ratio" at "all"
  find ?r where a worth ?x, b price ?y, ?r := ?x / ?y
  -> always: ?r = 1
"#,
    );
}

#[test]
fn a_date_depends_on_its_style() {
    let styles = r#"
claim Styles by A assumed because "g"
  modern calendar "julian"
  modern year_begins "01-01"
  court calendar "julian"
  court year_begins "03-25"
  xmas calendar "julian"
  xmas year_begins "12-25"
  papal calendar "gregorian"
  papal year_begins "01-01"
"#;
    holds(&format!(
        r#"{styles}
claim R by A from t because "g"
  entry date 1346-02-20 @court
  year date 1346 @court
  march date 1346-03 @court
  feast date 1346-12-27 @xmas
  xmas_year date 1346 @xmas
  new date 1582-10-15 @papal
  february date 1344-02 @modern
commit "all"
ask "February belongs to the end of the year" at "all"
  find ?d where entry date ?d
  -> always: ?d = 1347-02-20
ask "a whole year" at "all"
  find ?d where year date ?d
  -> always: ?d = 1346-03-25..1347-03-24
ask "a month cut by the beginning of the year" at "all"
  find ?d where march date ?d
  -> always: ?d = 1346-03-25..1346-03-31 | 1347-03-01..1347-03-24
ask "a year that begins at Christmas" at "all"
  find ?d, ?y where feast date ?d, xmas_year date ?y
  -> always: ?d = 1345-12-27, ?y = 1345-12-25..1346-12-24
ask "the day after 4 October 1582" at "all"
  find ?d where new date ?d
  -> always: ?d = 1582-10-15 @gregorian
ask "a leap month" at "all"
  find ?d where february date ?d
  -> always: ?d = 1344-02-01..1344-02-29
"#
    ));
    holds(&format!(
        r#"{styles}
claim R by A from t because "g"
  a date 1345-02-29 @modern
commit "all"
ask "no such day" at "all"
  whether a date ?d, ?d = ?d
  -> always: nothing
  -> gap: 1345-02-29 @modern does not exist in its style of dating
"#
    ));
}

#[test]
fn dates_are_calculated_in_days_and_years() {
    holds(
        r#"
claim R by A from t because "g"
  modern calendar "julian"
  modern year_begins "01-01"
  a date 1344-02-29 @modern
  b date 1344-03-01 | 1344-03-05 @modern
commit "all"
ask "days" at "all"
  find ?x, ?y, ?z where a date ?a, b date ?b, ?x := ?a + 1 [day], ?y := ?b - ?a, ?z := ?a + 1 [year]
  -> always: ?x = 1344-03-01, ?y = 1 | 5 [day], ?z = 1345-02-28
ask "bounds" at "all"
  find ?x, ?y, ?z where b date ?b, ?x := from(?b), ?y := until(?b), ?z := span(?b, ?b)
  -> always: ?x = 1344-03-01.., ?y = ..1344-03-05, ?z = 1344-03-01..1344-03-05
"#,
    );
}

#[test]
fn reported_words_are_no_claims() {
    holds(
        r#"
reported Q haan burned barn
claim R by A from t because "g"
  barbara said Q
commit "all"
ask "did he" at "all"
  whether haan burned barn
  -> always: nothing
ask "who said it" at "all"
  find ?who where ?who said ?q, ?q reports_subject haan, ?q reports_property "burned", ?q reports_value barn, ?q reports_denial "no"
  -> always: ?who = barbara
"#,
    );
}

#[test]
fn a_date_can_be_written_in_a_rule_or_a_question() {
    let styles = r#"
claim Styles by A assumed because "g"
  modern calendar "julian"
  modern year_begins "01-01"
"#;
    holds(&format!(
        r#"{styles}
claim R by A from t because "g"
  a date 1400-05-01 @modern
  ?x early yes if ?x date ?d, ?d < 1450 @modern
  a closed span(?d, 1410 @modern) if a date ?d
commit "all"
ask "in a comparison" at "all"
  find ?x where ?x date ?d, ?d < 1500-01-01 @modern
  -> always: ?x = a because R Styles
ask "as a value" at "all"
  whether a date 1400-05-01 @modern
  -> always: yes because R Styles
ask "in a rule" at "all"
  find ?x where ?x early yes
  -> always: ?x = a because R Styles
ask "in a conclusion" at "all"
  find ?d where a closed ?d
  -> always: ?d = 1400-05-01..1410-12-31
"#
    ));
    holds(
        r#"
claim R by A from t because "g"
  a date 1400-05-01 @modern
commit "all"
ask "unknown style" at "all"
  find ?x where ?x date ?d, ?d < 1500-01-01 @modern
  -> always: nothing
  -> gap: calendar or beginning of the year of modern is not established
"#,
    );
}

#[test]
fn a_date_that_does_not_matter_changes_nothing() {
    holds(
        r#"
claim R1 by A from t because "g"
  a colour red
  a date 1400 @modern
claim R2 by A from t because "g"
  a colour red
choice C by A one of R1, R2 because "g"
commit "all"
ask "colour" at "all"
  find ?x where a colour ?x
  -> always: ?x = red because R1
"#,
    );
}

#[test]
fn difference_is_found_from_both_sides() {
    holds(
        r#"
claim R1 by A from t because "g"
  not a is b
  b is x
  distinct c, d
  ?y other yes if ?y named ?z, not ?y is a
  b named "b"
commit "all"
ask "as written" at "all"
  whether a is b
  -> always: denied
ask "turned round" at "all"
  whether b is a
  -> always: denied
ask "by another name" at "all"
  whether a is x
  -> always: denied
ask "from a list" at "all"
  whether d is c
  -> always: denied
ask "in a rule" at "all"
  whether b other yes
  -> always: yes
ask "not said" at "all"
  whether a is c
  -> always: nothing
"#,
    );
}

/// The order of the names must not change how many things are known to differ.
#[test]
fn a_count_does_not_depend_on_names() {
    for open in ["a", "z"] {
        holds(&format!(
            r#"
claim R1 by A from t because "g"
  distinct m, n, o
  m kind mill
  n kind mill
  o kind mill
  {open} kind mill
commit "all"
ask "all" at "all"
  find ?n where ?n := count ?x of (?x kind mill)
  -> always: ?n = 3..4
"#
        ));
    }
}

/// The number of ways kept is limited. A contradiction through a way that was not
/// kept still concerns an answer that rests on it.
#[test]
fn a_contradiction_counts_even_if_its_way_was_not_kept() {
    let mut script = String::new();
    for i in 0..40 {
        script += &format!("claim R{i:02} by A from t because \"g\"\n  x kind mill\n");
    }
    script += r#"
claim Not by A from t because "g"
  not x kind mill
claim Last by A from t given Not, R39 because "g"
  y kind mill
commit "all"
ask "all" at "all"
  whether y kind mill
  -> contradiction: Not R00
"#;
    holds(&script);
}

/// Expected answers are compared by the combinations they name. The answer itself
/// leaves out choices that make no difference.
#[test]
fn an_answer_names_only_choices_that_matter() {
    let text = format!(
        r#"{START}
claim R1 by A from t because "g"
  x p one
claim R2 by A from t because "g"
  x p one
claim R3 by A from t because "g"
  x q left
claim R4 by A from t because "g"
  x q right
choice C1 by A one of R1, R2 because "g"
claim R5 by A from t because "g"
  x r up
claim R6 by A from t because "g"
  x r down
choice C2 by A one of R3, R4 because "g"
choice C3 by A one of R5, R6 because "g"
commit "all"
ask "both" at "all"
  find ?q, ?r where x p one, x q ?q, x r ?r
  -> R3 + R5: ?q = left, ?r = up
  -> R3 + R6: ?q = left, ?r = down
  -> R4 + R5: ?q = right, ?r = up
  -> R4 + R6: ?q = right, ?r = down
"#
    );
    let results = script::parse(&text).unwrap().check().unwrap();
    let answer = results[0].answer.to_string();
    assert!(answer.contains("R3 + R5: ?q = left"), "{answer}");
    assert!(!answer.contains("R1 + "), "{answer}");
}

#[test]
fn an_error_names_its_line() {
    let error = script::parse("on 2026-12-27\n\nnonsense\n").unwrap_err();
    assert!(error.to_string().contains("line 3"), "{error}");
}

/// Two names for the holder of one office are no contradiction as long as nobody
/// says that they belong to two people.
#[test]
fn a_single_value_with_two_names_stays_open() {
    holds(
        r#"
claim R1 by A from t because "g"
  office holder kolb
  office holder zeidler
claim One by A assumed because "g"
  single holder
commit "open"
claim R2 by A from t because "g"
  distinct kolb, zeidler
commit "two people"
ask "open" at "open"
  find ?x where office holder ?x
  -> always: ?x = kolb; ?x = zeidler
  -> gap: kolb and zeidler might be one thing
ask "two people" at "two people"
  find ?x where office holder ?x
  -> contradiction: One R1 R2
"#,
    );
}

#[test]
fn what_is_certain_rules_out_what_is_only_possible() {
    holds(
        r#"
claim R1 by A from t because "g"
  a n 1..5
  ?x size large if ?x n ?n, ?n > 3
claim R2 by A from t because "g"
  not a size large
commit "all"
ask "size" at "all"
  whether a size large
  -> always: denied because R2
"#,
    );
}

/// Silence counts only where someone claims that the record is complete, and only
/// as long as that claim stands.
#[test]
fn silence_of_a_complete_record_denies() {
    holds(
        r#"
claim R1 by A from t because "g"
  kolb member dyers
  haan member dyers
claim R2 by B from t because "g"
  zeidler member dyers
claim R3 by B from t because "g"
  zeidler lives_in town
  bader member coopers
choice C by B at most one of R2, R3 because "g"
claim List by A from t because "The leaves are numbered without a gap"
  complete ?x member dyers
claim W by A assumed because "g"
  ?x outsider yes if ?x lives_in town, not ?x member dyers
commit "complete"
withdraw List by A because "g"
commit "not complete"
ask "listed" at "complete"
  whether kolb member dyers
  -> always: yes
ask "missing in the list" at "complete"
  whether zeidler member dyers
  -> R2: yes
  -> R3 or neither R2 R3: denied because List
ask "a conclusion from silence" at "complete"
  whether zeidler outsider yes
  -> R3: yes because List R3 W
  -> R2 or neither R2 R3: nothing
ask "another list" at "complete"
  whether kolb member coopers
  -> always: nothing
ask "without the claim" at "not complete"
  whether zeidler outsider yes
  -> always: nothing
"#,
    );
    // Another name may turn up later as a name of someone who is listed.
    holds(
        r#"
claim R1 by A from t because "g"
  kolb member dyers
  z lives_in town
  complete ?x member dyers
commit "two names"
claim R2 by A from t because "g"
  z is kolb
commit "one man"
ask "two names" at "two names"
  whether z member dyers
  -> always: denied
ask "one man" at "one man"
  whether z member dyers
  -> always: yes
"#,
    );
    // Concluding membership from missing membership has no stable answer.
    holds(
        r#"
claim R1 by A from t because "g"
  z lives_in town
  complete ?x member dyers
  ?x member dyers if ?x lives_in town, not ?x member dyers
commit "all"
ask "circle" at "all"
  whether z member dyers
  -> refused: a rule counts what depends on its own result
"#,
    );
}

#[test]
fn zero_needs_a_reason() {
    holds(
        r#"
claim R1 by A from t because "g"
  a n 1
  b n 2
  not c member guild
claim R2 by A from t because "g"
  complete ?x member dyers
  complete zeidler journeyman ?x
commit "all"
ask "all excluded by comparison" at "all"
  find ?n where ?n := count ?x of (?x n ?m, ?m > 3)
  -> always: ?n = 0 because R1
ask "all excluded by denial" at "all"
  find ?n where ?n := count ?x of (?x member guild)
  -> always: ?n = 0 because R1
ask "complete" at "all"
  find ?n where ?n := count ?x of (zeidler journeyman ?x)
  -> always: ?n = 0 because R2
ask "somebody else" at "all"
  find ?n where ?n := count ?x of (a journeyman ?x)
  -> always: nothing
  -> gap: nothing was found to count or add
"#,
    );
}

#[test]
fn a_sum_can_be_taken_within_a_context() {
    holds(
        r#"
claim R1 by A from t because "g"
  a size 3 within law
  a size 5 within custom
  b size 4 within law
  distinct a, b
commit "all"
ask "in law" at "all"
  find ?n where ?n := sum ?x size within law of (?x size ?any within law)
  -> always: ?n = 7
ask "everywhere" at "all"
  find ?n where ?n := sum ?x size of (?x size ?any within law)
  -> always: nothing
  -> gap: 4 without a
"#,
    );
}

#[test]
fn a_question_can_set_an_interpretation_aside() {
    holds(
        r#"
claim R1 by A from t because "g"
  a p one
claim R2 by A from t replaces R1 because "g"
  a p two
claim R3 by A given R2 because "g"
  a q three
commit "all"
ask "as recorded" at "all"
  find ?x where a q ?x
  -> always: ?x = three
ask "without a premise" at "all" without R2
  find ?x where a q ?x
  -> always: nothing
ask "what it replaced" at "all" without R2
  find ?x where a p ?x
  -> always: ?x = one
ask "no such interpretation" at "all" without R9
  find ?x where a p ?x
  -> refused: no record mentions R9
"#,
    );
}

/// With several conditions a denial answers the question as a whole.
#[test]
fn a_denied_condition_makes_the_answer_no() {
    holds(
        r#"
claim R1 by A from t because "g"
  a p b
  not a q b
commit "all"
ask "both" at "all"
  whether a p b, a q b
  -> always: no because R1
"#,
    );
}

/// "No" needs a reason for every candidate. One of which nothing is known leaves
/// the question open.
#[test]
fn one_failing_candidate_is_not_a_no() {
    holds(
        r#"
claim R1 by A from t because "g"
  term_1 year 1430
  term_2 year 1431
  term_1 holder kolb
  book since 1612
commit "all"
ask "another term" at "all"
  whether ?t year ?y, ?y = 1431, ?t holder kolb
  -> always: nothing
ask "counted" at "all"
  find ?n where ?n := count ?t of (?t year ?y, ?y = 1431, ?t holder kolb)
  -> always: nothing
  -> gap: nothing was found to count or add
ask "every term" at "all"
  whether ?t year ?y, ?y = 1440, ?t holder kolb
  -> always: no because R1
ask "an owner before the book existed" at "all"
  whether book since ?a, ?a <= 1590, ?who holder book
  -> always: no because R1
"#,
    );
}

/// Found by an independent review of the code. Each example gave a wrong answer.
#[test]
fn what_is_found_does_not_depend_on_how_a_unit_is_asked_for() {
    holds(
        r#"
claim R1 by A from t because "g"
  a price 2 [lb]
claim R2 by A from t because "g"
  not ?x cheap yes if ?x price ?n [?u], ?u = lb
claim R3 by A from t because "g"
  b price 2 [lb]
commit "one"
claim R4 by A from t because "g"
  a cheap yes
commit "two"
ask "unit compared later" at "one"
  find ?x where ?x price ?n [?u], ?u = lb
  -> always: ?x = a; ?x = b
ask "contradiction through a unit" at "two"
  whether a cheap yes
  -> contradiction: R1 R2 R4
"#,
    );
}

#[test]
fn completeness_denies_only_what_can_be_compared() {
    holds(
        r#"
claim R1 by A from t because "g"
  complete a born ?d
  a born 1400-05-01 @xmas
  complete a price ?n
  a price 2 [lb]
  complete ?x likes ?x
  b likes b
commit "all"
ask "a date of unknown style" at "all"
  whether a born 1400-05-01 @xmas
  -> always: nothing
  -> gap: the calendar or beginning of the year of xmas is not established
ask "another unit" at "all"
  whether a price 480 [d]
  -> always: nothing
ask "another amount" at "all"
  whether a price 3 [lb]
  -> always: denied because R1
ask "not covered" at "all"
  whether a likes b
  -> always: nothing
ask "covered" at "all"
  whether a likes a
  -> always: denied because R1
"#,
    );
}

#[test]
fn one_certain_failure_is_enough_for_a_no() {
    holds(
        r#"
claim R1 by A from t because "g"
  a n 1..5
  not a q b
  a colour "blue"
  a p b
commit "all"
ask "after something possible" at "all"
  whether a n ?x, ?x > 3, a q b
  -> always: no because R1
ask "in the other order" at "all"
  whether a q b, a n ?x, ?x > 3
  -> always: no because R1
ask "none is red" at "all"
  find ?n where ?n := count ?x of (?x colour ?c, ?c = "red")
  -> always: ?n = 0 because R1
ask "the opposite is recorded" at "all"
  whether not a p b
  -> always: no because R1
"#,
    );
}

#[test]
fn other_names_are_found_under_each_name() {
    holds(
        r#"
claim R1 by A from t because "g"
  a is b
commit "all"
ask "of the first" at "all"
  find ?x where a is ?x
  -> always: ?x = b because R1
ask "of the second" at "all"
  find ?x where b is ?x
  -> always: ?x = a because R1
"#,
    );
}

/// Nobody claims that a report was made, so it cannot draw a dispute into every
/// answer.
#[test]
fn a_dispute_about_a_report_affects_only_those_who_dispute_it() {
    holds(
        r#"
reported Q haan burned barn
claim R1 by A from t because "g"
  a p b
claim R2 by A from t because "g"
  not Q reports_value barn
commit "all"
ask "unrelated" at "all"
  find ?x where a p ?x
  -> always: ?x = b because R1
"#,
    );
}

#[test]
fn the_last_open_reading_need_not_hold() {
    holds(
        r#"
claim R1 by A from t because "g"
  a p one
claim R2 by A from t because "g"
  a p two
choice K by A at most one of R1, R2 because "g"
adopt R1 by A because "g"
withdraw R2 by A because "g"
commit "all"
ask "for everyone" at "all"
  find ?x where a p ?x
  -> R1: ?x = one
  -> neither R1: nothing
ask "for whoever adopted it" at "all" as A
  find ?x where a p ?x
  -> always: ?x = one
"#,
    );
}

/// A comment must never take the next line with it.
#[test]
fn a_comment_ends_with_its_line() {
    holds(
        r#"
claim R1 by A from t because "g # no comment"
  a p b # as noted,
  c p d
  distinct a, # the first
    c
commit "all"
ask "second line" at "all"
  find ?x where c p ?x
  -> always: ?x = d
ask "joined line" at "all"
  whether a = c
  -> always: no because R1
"#,
    );
}

#[test]
fn everything_that_can_be_stored_can_be_written() {
    holds(
        r#"
trace later of S "line \"2\"" feature "a hole # and a \\ backslash"
claim R1 by A from later because "g \u{E9}\n"
  a p "say \"no\" # to it"
  a born ..
  b born .. @modern
claim R2 by A assumed because "g"
  ?x tall yes if ?x born ?n, (?n + 1) * 2 > 3
commit "all \"in\" one"
ask "text" at "all \"in\" one"
  find ?x where a p ?x
  -> always: ?x = "say \"no\" # to it"
ask "any number" at "all \"in\" one"
  whether a tall yes
  -> always: possibly
"#,
    );
    refuses(
        "claim R by A assumed because \"a \\q\"\n  a p b",
        "has no meaning",
    );
    refuses("claim R by A assumed because \"a \\", "not closed");
    refuses(
        "claim R by A assumed because \"\\u{D800}\"\n  a p b",
        "with its number",
    );
    refuses("trace x of nowhere \"1\" wording \"w\"", "source nowhere");
}

#[test]
fn what_could_be_misread_is_refused() {
    let sum = |terms: usize| vec!["1"; terms].join(" + ");
    // Each kind of nesting stays within its own limit, and together they go too deep.
    let (times, plus) = (" * 1".repeat(60), " + 1".repeat(60));
    let deepest = (0..60).fold("1".to_string(), |inner, _| {
        format!("({inner}{times}{plus})")
    });
    for (claims, reason) in [
        (
            "?x p ?n if ?x q ?n, ?n := count ?y of (?y q 1)",
            "?n already has a value",
        ),
        ("?x p ?m if ?x q ?n, ?m := ?n-1", "expected"),
        ("a is b within law", "identity cannot be limited"),
        ("a dated 1415..1412 | 1420 @modern", "ends before it begins"),
        (&format!("?x p {} if ?x q ?n", sum(40)), "nested too deeply"),
        (&format!("?x p {} if ?x q ?n", sum(4000)), "too many steps"),
        (&format!("?x p {deepest} if ?x q ?n"), "nested too deeply"),
        (
            &format!("?x p 1 if ?x q ?n, ?n < {deepest}"),
            "nested too deeply",
        ),
        (
            &format!("a p {}1{}", "(".repeat(20_000), ")".repeat(20_000)),
            "nested too deeply",
        ),
    ] {
        refuses(
            &format!("claim R by A assumed because \"g\"\n  {claims}"),
            reason,
        );
    }
    let on = START.replace("2026-12-27", "2026-02-31");
    let claim = "claim R by A assumed because \"g\"\n  a p b\ncommit \"all\"\n";
    let error = script::parse(&format!("{on}{claim}"))
        .and_then(|script| script.check())
        .unwrap_err()
        .to_string();
    assert!(error.contains("is not a date"), "{error}");
}

#[test]
fn a_calculation_out_of_reach_gives_a_gap() {
    holds(
        r#"
claim Styles by A assumed because "g"
  modern calendar "julian"
  modern year_begins "01-01"
claim R1 by A from t because "g"
  a date 1400-05-01 @modern
  a n 6
  a m 5..
commit "all"
ask "beyond every calendar" at "all"
  find ?x where a date ?d, ?x := ?d + 9000000000000000000 [day]
  -> always: nothing
ask "a variable is divided" at "all"
  whether a n ?x, 3 = ?x/2
  -> always: yes because R1
ask "both orders of a product" at "all"
  find ?x, ?y where a m ?m, ?x := 2 * ?m, ?y := ?m * 2
  -> always: ?x = 10.., ?y = 10.. because R1
ask "as nobody" at "all" as Nobody
  whether a n 6
  -> refused: no record mentions Nobody
"#,
    );
}

/// Rules that combine everything with everything end in a refusal, and a chain of
/// realistic length in an answer.
#[test]
fn long_evaluations_end() {
    let chain: String = (0..60)
        .map(|at| format!("  p{at} next p{}\n", at + 1))
        .collect();
    holds(&format!(
        r#"
claim R1 by A from t because "g"
{chain}  ?x before ?y if ?x next ?y
  ?x before ?z if ?x next ?y, ?y before ?z
commit "all"
ask "over the whole chain" at "all"
  whether p0 before p60
  -> always: yes because R1
"#
    ));
    holds(
        r#"
claim R1 by A from t because "g"
  a n 1
  a n ?m + ?k if a n ?m, a n ?k
commit "all"
ask "endless" at "all"
  whether a n 3
  -> refused: the rules lead to ever new values or to too many
"#,
    );
}

/// The following examples come from a search for wrong answers by someone who did
/// not know the code.
#[test]
fn a_missing_value_is_no_value() {
    holds(
        r#"
claim R1 by A from t because "g"
  hans father absent not_recorded
  peter father absent not_recorded
  farm owner absent not_applicable
  ?x sibling ?y if ?x father ?f, ?y father ?f
  ?x orphan_of_record yes if ?x father absent not_recorded
commit "all"
ask "two missing fathers" at "all"
  whether hans sibling peter
  -> always: nothing
ask "compared" at "all"
  whether hans father ?f, peter father ?g, ?f = ?g
  -> always: nothing
ask "counted" at "all"
  find ?n where ?n := count ?x of (farm owner ?x)
  -> always: nothing
ask "whether there is one" at "all"
  whether farm owner ?x
  -> always: nothing
ask "asked for" at "all"
  find ?x where farm owner ?x
  -> always: ?x = absent not_applicable
ask "the reason named" at "all"
  find ?x where ?x orphan_of_record yes
  -> always: ?x = hans; ?x = peter
"#,
    );
}

#[test]
fn a_value_contradicts_that_there_can_be_none() {
    holds(
        r#"
claim R1 by A from t because "g"
  guild born absent not_applicable
claim R2 by A from t because "g"
  guild born 1500
claim R3 by A from t because "g"
  charter place absent illegible
  charter place graz
commit "all"
ask "no value possible" at "all"
  find ?x where guild born ?x
  -> contradiction: R1 R2
ask "illegible in one place" at "all"
  whether charter place graz
  -> always: yes because R3
"#,
    );
}

#[test]
fn contexts_overlap_unless_someone_says_otherwise() {
    let records = r#"
context y1431 "1431"
context y1440 "1440"
context may1440 "May 1440" in y1440
claim R1 by A from t because "g"
  hans holds mayor within y1431
claim R2 by A from t because "g"
  hans holds abbot within y1440
claim R3 by A from t because "g"
  mayor excludes abbot within may1440
claim R4 by A assumed because "g"
  not ?p holds ?o if ?p holds ?q, ?q excludes ?o
"#;
    holds(&format!(
        r#"{records}
commit "all"
ask "both at once" at "all"
  find ?o where hans holds ?o within y1440
  -> contradiction: R1 R2 R3 R4
"#
    ));
    holds(&format!(
        r#"{records}
claim R5 by A assumed because "g"
  disjoint y1431, y1440
commit "all"
ask "one after the other" at "all"
  find ?o where hans holds ?o within y1440
  -> always: ?o = abbot because R2
"#
    ));
}

#[test]
fn a_count_is_limited_only_where_it_has_to_be() {
    holds(
        r#"
claim R1 by A from t because "g"
  anna lives lane within law
claim R2 by A from t because "g"
  anna lives town
commit "all"
ask "how many" at "all"
  find ?n where ?n := count ?x of (?x lives ?y)
  -> always: ?n = 1 because R2
"#,
    );
}

#[test]
fn a_range_asks_for_any_value_in_it() {
    holds(
        r#"
claim Styles by A assumed because "g"
  modern calendar "julian"
  modern year_begins "01-01"
  court calendar "julian"
  court year_begins "03-25"
claim R1 by A from t because "g"
  sale date 1412-10-16 @modern
  gift date 1346-03 @court
  x age 5
  y age 1..9
  not z age 1..9
  not y age 3
commit "all"
ask "in October" at "all"
  whether sale date 1412-10 @modern
  -> always: yes because R1 Styles
ask "possibly in the range" at "all"
  whether y age 5..20
  -> always: possibly
ask "in a denied range" at "all"
  whether z age 4
  -> always: denied because R1
ask "excluded from a range" at "all"
  whether y age 3
  -> always: denied because R1
ask "one value for both" at "all"
  find ?n where y age ?n, x age ?n
  -> always: possibly ?n = 5
ask "narrowed by comparison" at "all"
  whether y age ?n, ?n < 3, ?n > 3
  -> always: no because R1
ask "a month in two parts" at "all"
  find ?d where gift date ?d
  -> always: ?d = 1346-03-25..1346-03-31 | 1347-03-01..1347-03-24
"#,
    );
}

#[test]
fn a_single_value_excludes_every_other() {
    holds(
        r#"
claim R1 by A from t because "g"
  x age 5
  y age 1..9
  x rank 1 within law
  x owner anna
claim R2 by A assumed because "g"
  single rank
  single age
  single owner
  not anna is bert
commit "all"
ask "another number" at "all"
  whether x age 6
  -> always: denied because R1 R2
ask "only in one law" at "all"
  whether x rank 2
  -> always: denied within law because R1 R2
ask "outside the range" at "all"
  whether y age 12
  -> always: denied because R1 R2
ask "another owner" at "all"
  whether x owner bert
  -> always: denied because R1 R2
ask "perhaps another name" at "all"
  whether x owner lane
  -> refused: no record mentions lane
ask "sameness can always be asked" at "all"
  whether bert is anna
  -> always: denied because R2
"#,
    );
}

#[test]
fn a_machine_does_not_divide_what_a_person_has_adopted() {
    let records = r#"
claim X by A from t because "g"
  a trade miller
claim Y by A from t because "g"
  b trade smith
adopt X by A because "g"
adopt Y by A because "g"
adopt X by B because "g"
adopt Y by B because "g"
choice C by M one of X, Y because "g"
commit "proposed"
adopt C by A because "g"
commit "adopted"
release C by B because "g"
commit "released by another"
release C by A because "g"
commit "released"
ask "open" at "proposed"
  find ?x where a trade ?x
  -> X: ?x = miller
  -> Y: nothing
ask "not adopted" at "proposed" as A
  find ?x where a trade ?x
  -> always: ?x = miller
ask "adopted" at "adopted" as A
  find ?x where a trade ?x
  -> X: ?x = miller
  -> Y: nothing
ask "still not adopted" at "adopted" as B
  find ?x where a trade ?x
  -> always: ?x = miller
ask "what others release stays adopted" at "released by another" as A
  find ?x where a trade ?x
  -> X: ?x = miller
  -> Y: nothing
ask "released for everyone else" at "released by another"
  find ?x where a trade ?x
  -> always: ?x = miller
ask "released by oneself" at "released" as A
  find ?x where a trade ?x
  -> always: ?x = miller
"#;
    holds(records);
    let choice = "claim P by A from t because \"g\"\n  a p b\nclaim Q by A from t because \"g\"\n  a p c\n\
                  choice D by M one of P, Q because \"g\"\n";
    refuses(
        &format!("{choice}reject D by A because \"g\""),
        "D is a choice",
    );
    refuses(
        &format!("{choice}adopt D by M because \"g\""),
        "can neither adopt nor reject",
    );
}

#[test]
fn an_unrelated_contradiction_leaves_other_units_alone() {
    holds(
        r#"
claim P by A from t because "g"
  sale price 5 [lb]
claim Rates by A from t because "g"
  single rate
  lb rate 2
claim D3 by A from t because "g"
  d rate 3
claim D4 by A from t because "g"
  d rate 4
commit "all"
ask "the unit is open" at "all"
  find ?n, ?u, ?r where sale price ?n [?u], ?u rate ?r
  -> always: ?n = 5, ?r = 2, ?u = lb because P Rates
ask "the contradiction itself" at "all"
  find ?r where d rate ?r
  -> contradiction: D3 D4 Rates
"#,
    );
}

/// An amount in another unit matters although it is no answer itself.
#[test]
fn an_amount_in_another_unit_keeps_a_record_from_denying() {
    holds(
        r#"
claim All by A assumed because "g"
  complete ?x price ?n
claim P by A from t because "g"
  sale price 5 [lb]
commit "all"
ask "whether" at "all"
  whether sale price 5 [d]
  -> always: nothing
  -> gap: 5 [lb] and 5 [d] cannot be compared
ask "count" at "all"
  find ?n where ?n := count ?x of (?x price 5 [d])
  -> always: nothing
  -> gap: 5 [lb] and 5 [d] cannot be compared
"#,
    );
}

/// Also if the predecessor was withdrawn as well.
#[test]
fn a_replacement_takes_the_place_of_a_withdrawn_member() {
    holds(
        r#"
claim Old by A from t because "g"
  a p b
claim Other by A from t because "g"
  a p c
choice C by A one of Old, Other because "g"
claim New by A from t replaces Old because "g"
  a p d
withdraw Old by A because "g"
commit "all"
ask "who" at "all"
  find ?y where a p ?y
  -> New: ?y = d
  -> Other: ?y = c
"#,
    );
}

/// How certain the occasion is says nothing about what is counted, added or stated.
#[test]
fn an_uncertain_occasion_leaves_a_count_and_a_sum_exact() {
    holds(
        r#"
claim Facts by A from t because "g"
  estate surveyed yes
  estate measured 3..6
  estate owns field
  field size 4
  complete estate owns ?y
claim Count by A from t because "g"
  ?x fields ?n if ?x measured ?m, ?m >= 5, ?n := count ?y of (?x owns ?y)
claim Sum by A from t because "g"
  ?x area ?n if ?x measured ?m, ?m >= 5, ?n := sum ?y size of (?x owns ?y)
claim None by A from t because "g"
  ?x lost field if ?x measured ?m, ?m >= 5, not ?x owns field
commit "all"
ask "count" at "all"
  find ?n where estate fields ?n
  -> always: possibly ?n = 1
ask "sum" at "all"
  find ?n where estate area ?n
  -> always: possibly ?n = 4
ask "what is stated is not missing" at "all"
  whether estate lost field
  -> always: nothing
"#,
    );
}

/// Another value denies only where both statements can apply.
#[test]
fn a_single_value_elsewhere_denies_nothing_here() {
    holds(
        r#"
claim Facts by A from t because "g"
  a p b within law
  a q c within custom
  not b is c
  single q
  disjoint law, custom
claim Rule by A from t because "g"
  ?x r ?y if ?x p ?y, not ?x q ?y
commit "all"
ask "whether" at "all"
  whether a r b
  -> always: nothing
"#,
    );
}

/// The dispute lies outside the question, but it rules out a member of a choice.
#[test]
fn two_values_elsewhere_settle_a_choice() {
    holds(
        r#"
claim R1 by A from t because "g"
  a p b
  x q y1
claim R2 by A from t because "g"
  x q y2
choice C by A one of R1, R2 because "g"
claim Other by B from t because "g"
  a p c
claim One by A assumed because "g"
  single p
  not b is c
commit "all"
ask "what remains" at "all"
  find ?y where x q ?y
  -> always: ?y = y2
"#,
    );
}

/// The same, where the two values belong together only through an identity.
#[test]
fn two_values_of_one_thing_with_two_names_settle_a_choice() {
    holds(
        r#"
claim R1 by A from t because "g"
  a p b
  x q y1
claim R2 by A from t because "g"
  x q y2
choice C by A one of R1, R2 because "g"
claim Other by B from t because "g"
  z p c
claim Same by B from t because "g"
  a is z
claim One by A assumed because "g"
  single p
  not b is c
commit "all"
ask "what remains" at "all"
  find ?y where x q ?y
  -> always: ?y = y2
"#,
    );
}

/// A missing value equals no date, so it does not matter that the style of the date
/// is unknown.
#[test]
fn a_missing_value_has_nothing_to_do_with_an_unknown_style() {
    let records = r#"
claim R by A from t because "g"
  a date 1402 @xmas
commit "all"
ask "whether it is missing" at "all"
  whether a date absent not_recorded
  -> always: nothing
"#;
    holds(records);
    let script = script::parse(&format!("{START}{records}")).unwrap();
    let answer = script.check().unwrap()[0].answer.to_string();
    assert!(!answer.contains("gap"), "{answer}");
}

/// Whoever asks for amounts in one unit finds those in another that is the same.
#[test]
fn a_unit_can_have_two_names() {
    holds(
        r#"
claim Price by A from t because "g"
  a price 3 [lb]
claim Same by B from t because "g"
  d is lb
commit "all"
ask "under the other name" at "all"
  find ?n where a price ?n [d]
  -> always: ?n = 3 because Price Same
"#,
    );
}

/// Of a number nothing is recorded, so a complete record does not deny anything of it.
#[test]
fn a_complete_record_says_nothing_of_a_number() {
    holds(
        r#"
claim Record by A assumed because "g"
  complete ?x r ?y
claim Value by A from t because "g"
  a p 4
commit "all"
ask "of the number" at "all"
  find ?n where ?n := count ?y of (?y p ?z, ?m := count ?w of (?z r ?w), ?m >= 1)
  -> always: nothing
ask "of the thing" at "all"
  find ?n where ?n := count ?w of (a r ?w)
  -> always: ?n = 0
"#,
    );
}
