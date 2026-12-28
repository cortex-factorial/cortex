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
            args.extend(["--saw", "seen"]);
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
