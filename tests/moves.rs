mod common;

use common::*;
use cotx::{Move, State};

fn walk(bench: &Bench, id: &str, moves: &[&str]) {
    for name in moves {
        let step = Move::named(name).unwrap();
        let room = match step.rule().who {
            cotx::Who::Issuer => "ORC",
            cotx::Who::Receiver => "WEB",
        };
        let mut args = vec![*name, id, "--as", room];
        if step.rule().needs_saw {
            let saw = if step == Move::Check {
                "pass seen.md"
            } else {
                "seen"
            };
            args.extend(["--saw", saw]);
        }
        assert_eq!(
            bench.succeeds(&args),
            format!("{id} {} by {room}", step.rule().done)
        );
        assert_eq!(bench.state(id), step.rule().to);
    }
}

fn paths() -> [(State, &'static [&'static str]); 6] {
    [
        (State::Issued, &[]),
        (State::Accepted, &["accept"]),
        (State::Waiting, &["accept", "wait"]),
        (State::Delivered, &["accept", "deliver"]),
        (State::Closed, &["accept", "deliver", "check"]),
        (State::Cancelled, &["cancel"]),
    ]
}

#[test]
fn every_move_from_every_state_follows_the_table() {
    let bench = Bench::new();
    for (place, (state, path)) in paths().into_iter().enumerate() {
        for (number, step) in Move::ALL.into_iter().enumerate() {
            let title = format!("ticket {place} {number}");
            let line = bench.succeeds(&[
                "issue", "--as", "ORC", "--to", "WEB", "--in", "a/b", "--title", &title, "--uat",
                "u",
            ]);
            let id = line.split(' ').next().unwrap();
            walk(&bench, id, path);
            let rule = step.rule();
            if rule.from.contains(&state) {
                walk(&bench, id, &[rule.word]);
                continue;
            }
            let (right, wrong) = match rule.who {
                cotx::Who::Issuer => ("ORC", "WEB"),
                cotx::Who::Receiver => ("WEB", "ORC"),
            };
            for room in [right, wrong] {
                let mut args = vec![rule.word, id, "--as", room];
                if rule.needs_saw {
                    args.extend(["--saw", "x"]);
                }
                bench.refused(&args, &format!("is {}; {}", state.word(), rule.word));
            }
        }
    }
}

#[test]
fn each_move_is_for_one_side_and_most_need_saw() {
    let bench = Bench::new();
    for (place, step) in Move::ALL.into_iter().enumerate() {
        let rule = step.rule();
        let title = format!("ticket {place}");
        let line = bench.succeeds(&[
            "issue", "--as", "ORC", "--to", "WEB", "--in", "a/b", "--title", &title, "--uat", "u",
        ]);
        let id = line.split(' ').next().unwrap();
        let (_, path) = paths()
            .into_iter()
            .find(|(state, _)| *state == rule.from[0])
            .unwrap();
        walk(&bench, id, path);
        let (right, wrong) = match rule.who {
            cotx::Who::Issuer => ("ORC", "WEB"),
            cotx::Who::Receiver => ("WEB", "ORC"),
        };
        for room in [wrong, "API"] {
            let mut args = vec![rule.word, id, "--as", room];
            if rule.needs_saw {
                args.extend(["--saw", "x"]);
            }
            bench.refused(&args, &format!("only {right} may {}", rule.word));
        }
        if rule.needs_saw {
            bench.refused(&[rule.word, id, "--as", right], "blank: --saw");
            bench.refused(
                &[rule.word, id, "--as", right, "--saw", " "],
                "blank: --saw",
            );
        }
    }
}

#[test]
fn reject_and_wait_lead_back_to_delivery() {
    let bench = Bench::new();
    let id = bench.issued();
    walk(
        &bench,
        &id,
        &[
            "accept", "wait", "wait", "accept", "wait", "deliver", "reject", "wait", "deliver",
            "reject", "deliver", "check",
        ],
    );
}

#[test]
fn a_retried_issue_writes_nothing_while_the_first_is_untouched() {
    let bench = Bench::new();
    let id = bench.issued();
    let rows = bench.rows();
    assert_eq!(
        bench.succeeds(&ISSUE),
        format!("{id} issued to WEB already")
    );
    assert_eq!(bench.rows(), rows);
    for (option, value) in [
        ("--to", "API"),
        ("--in", "site/other"),
        ("--title", "other"),
        ("--uat", "other"),
        ("--as", "API"),
    ] {
        let line = bench.succeeds(&issue_with(option, value));
        assert!(!line.ends_with("already"), "{option}: {line}");
    }
    let mut with_body = ISSUE.to_vec();
    with_body.extend(["--body", "more"]);
    assert!(!bench.succeeds(&with_body).ends_with("already"));
    assert!(bench.succeeds(&with_body).ends_with("already"));
    walk(&bench, &id, &["accept"]);
    let again = bench.succeeds(&ISSUE);
    assert!(!again.ends_with("already"), "{again}");
    assert_eq!(
        bench.succeeds(&ISSUE),
        format!("{} already", again.trim_end())
    );
}

#[test]
fn a_retry_with_a_key_in_it_is_still_a_retry() {
    let bench = Bench::new();
    let body: &'static str = format!("password={}", "hunter2x").leak();
    let mut args = ISSUE.to_vec();
    args.extend(["--body", body]);
    bench.succeeds(&args);
    assert!(bench.succeeds(&args).ends_with("already"));
}

fn delivered_with(bench: &Bench, title: &str, uat: &str) -> String {
    let line = bench.succeeds(&[
        "issue", "--as", "ORC", "--to", "WEB", "--in", "a/b", "--title", title, "--uat", uat,
    ]);
    let id = line.split(' ').next().unwrap().to_string();
    walk(bench, &id, &["accept", "deliver"]);
    id
}

#[test]
fn every_item_needs_a_pass_with_something_behind_it() {
    let bench = Bench::new();
    let id = delivered_with(&bench, "three", "1) opens 2) adds up to 12 3) saved");
    let check = |saws: &[&str]| {
        let mut args = vec!["check", id.as_str(), "--as", "ORC"];
        for saw in saws {
            args.extend(["--saw", saw]);
        }
        args.into_iter().map(String::from).collect::<Vec<_>>()
    };
    let rows = bench.rows();
    for (saws, wrong) in [
        (&["pass a.md"][..], "1 answers for 3 items"),
        (
            &["pass a.md", "pass 12", "pass b.md", "pass c.md"],
            "4 answers for 3 items",
        ),
        (
            &["pass a.md", "fail: 13", "pass b.md"],
            "answer 2 does not begin with pass",
        ),
        (
            &["pass a.md", "partly 12", "pass b.md"],
            "answer 2 does not begin with pass",
        ),
        (
            &["pass a.md", "passed 12", "pass b.md"],
            "answer 2 does not begin with pass",
        ),
        (
            &["pass a.md", "pass 12", "pass looks fine"],
            "answer 3 names no file",
        ),
        (&["pass", "pass 12", "pass b.md"], "answer 1 names no file"),
    ] {
        let args = check(saws);
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        bench.refused(&args, wrong);
        assert_eq!(bench.state(&id), State::Delivered);
    }
    assert_eq!(bench.rows(), rows);
    let args = check(&["pass a.md", "Pass: ran it, 12", "pass b.md"]);
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    bench.succeeds(&args);
    assert_eq!(bench.state(&id), State::Closed);
}

#[test]
fn items_are_numbers_or_lines_and_one_sentence_is_one_item() {
    let bench = Bench::new();
    for (title, uat, count) in [
        ("sentence", "node count.js prints 12; the file is there", 1),
        ("lines", "opens\n\nadds up", 2),
        ("dots", "1. opens 2. adds up to 3.5", 2),
        ("price", "the total is 1) in the list", 1),
        ("thai", "1) เปิดได้ 2) ยอดตรง", 2),
    ] {
        let id = delivered_with(&bench, title, uat);
        let mut args = vec!["check", id.as_str(), "--as", "ORC"];
        for _ in 0..count {
            args.extend(["--saw", "pass seen.md"]);
        }
        bench.succeeds(&args);
    }
}

#[test]
fn a_reject_stays_free_text() {
    let bench = Bench::new();
    let id = delivered_with(&bench, "question", "1) a 2) b");
    bench.succeeds(&[
        "reject",
        &id,
        "--as",
        "ORC",
        "--saw",
        "answer: the blue one",
    ]);
}
