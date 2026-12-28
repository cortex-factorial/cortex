mod common;

use std::process::{Child, Output, Stdio};
use std::thread;
use std::time::Duration;

use common::*;
use cotx::{Draft, Error, Move, State};

#[test]
fn full_path_from_issue_to_deliver() {
    let bench = Bench::new();
    assert_eq!(bench.succeeds(&ISSUE), "5 issued to WEB");
    assert_eq!(bench.state("5"), State::Issued);
    assert_eq!(
        bench.succeeds(&["accept", "5", "--as", "WEB"]),
        "5 accepted by WEB"
    );
    assert_eq!(bench.state("5"), State::Accepted);
    assert_eq!(
        bench.succeeds(&["deliver", "5", "--as", "WEB", "--saw", "opened it"]),
        "5 delivered by WEB"
    );
    assert_eq!(bench.state("5"), State::Delivered);
    assert_eq!(bench.rows(), 7);
    let (at, kind, path, body): (String, String, String, String) = bench
        .sql()
        .query_row(
            "SELECT at, kind, path, body FROM log WHERE id = 7 AND of = 5 AND to_room IS NULL",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .unwrap();
    assert_eq!((kind.as_str(), path.as_str()), ("deliver", "site/home"));
    assert_eq!(body, "opened it");
    assert_eq!((at.len(), &at[10..11], &at[19..]), (20, "T", "Z"));
}

#[test]
fn issue_names_every_missing_option() {
    let bench = Bench::new();
    bench.refused(
        &["issue"],
        "missing or blank: --as, --to, --in, --title, --uat;",
    );
    bench.refused(
        &["issue", "--as", "ORC", "--in", "a/b", "--title", "  "],
        "missing or blank: --to, --title, --uat;",
    );
    for option in ["--as", "--to", "--in", "--title", "--uat"] {
        bench.refused(
            &issue_with(option, " \t "),
            &format!("blank: {option}; give"),
        );
    }
}

#[test]
fn issue_refuses_bad_rooms() {
    let bench = Bench::new();
    bench.refused(&issue_with("--as", "NOPE"), "no room NOPE");
    bench.refused(&issue_with("--to", "NOPE"), "no room NOPE");
    bench.refused(&issue_with("--to", "web"), "no room web");
    bench.refused(&issue_with("--to", "ORC"), "--to is the issuer ORC");
    bench.refused(&issue_with("--to", "NO\nPE"), "no room NO PE");
}

#[test]
fn title_limit_counts_thai_characters() {
    let bench = Bench::new();
    let exact: &'static str = "ก".repeat(200).leak();
    let over: &'static str = "ก".repeat(201).leak();
    bench.refused(&issue_with("--title", over), "201 characters");
    bench.succeeds(&issue_with("--title", exact));
    let ledger = cotx::open(&bench.db).unwrap();
    assert_eq!(cotx::ticket(&ledger, 5).unwrap().title, exact);
}

#[test]
fn thai_text_is_kept_unchanged() {
    let bench = Bench::new();
    let title = "แก้เมนูให้เปิดได้  ครับ";
    let uat = "กดแล้วเห็นเมนู";
    let body = "บรรทัดแรก\nบรรทัดสอง";
    let line = bench.succeeds(&[
        "issue",
        "--as",
        "ORC",
        "--to",
        "ห้องเว็บ",
        "--in",
        "เว็บ/หน้าแรก",
        "--title",
        title,
        "--uat",
        uat,
        "--body",
        body,
    ]);
    assert_eq!(line, "5 issued to ห้องเว็บ");
    bench.succeeds(&["accept", "5", "--as", "ห้องเว็บ"]);
    bench.succeeds(&["deliver", "5", "--as", "ห้องเว็บ", "--saw", "เปิดแล้ว เห็นเมนู"]);
    let ledger = cotx::open(&bench.db).unwrap();
    let ticket = cotx::ticket(&ledger, 5).unwrap();
    assert_eq!(ticket.title, title);
    assert_eq!(ticket.path, "เว็บ/หน้าแรก");
    assert_eq!((ticket.body.as_str(), ticket.uat.as_str()), (body, uat));
    assert_eq!(
        (ticket.issuer.as_str(), ticket.receiver.as_str()),
        ("ORC", "ห้องเว็บ")
    );
    let saw: String = bench
        .sql()
        .query_row("SELECT body FROM log WHERE id = 7", [], |row| row.get(0))
        .unwrap();
    assert_eq!(saw, "เปิดแล้ว เห็นเมนู");
}

#[test]
fn accept_refusals() {
    let bench = Bench::new();
    bench.refused(&["accept", "99", "--as", "WEB"], "no ticket 99");
    bench.refused(&["accept", "1", "--as", "WEB"], "row 1 is not a ticket");
    let id = bench.issued();
    bench.refused(&["accept", &id], "blank: --as");
    bench.refused(&["accept", &id, "--as", " "], "blank: --as");
    bench.refused(&["accept", &id, "--as", "API"], "only WEB may accept");
    bench.refused(&["accept", &id, "--as", "ORC"], "only WEB may accept");
    bench.succeeds(&["accept", &id, "--as", "WEB"]);
    bench.refused(&["accept", &id, "--as", "WEB"], "is accepted");
    bench.refused(&["accept", "6", "--as", "WEB"], "row 6 is not a ticket");
    bench.succeeds(&["deliver", &id, "--as", "WEB", "--saw", "x"]);
    bench.refused(&["accept", &id, "--as", "WEB"], "is delivered");
}

#[test]
fn deliver_refusals() {
    let bench = Bench::new();
    let saw = ["--saw", "ran it"];
    bench.refused(
        &["deliver", "99", "--as", "WEB", saw[0], saw[1]],
        "no ticket 99",
    );
    bench.refused(
        &["deliver", "1", "--as", "WEB", saw[0], saw[1]],
        "not a ticket",
    );
    let id = bench.issued();
    bench.refused(
        &["deliver", &id, "--as", "WEB", saw[0], saw[1]],
        "is issued; deliver needs it accepted",
    );
    bench.succeeds(&["accept", &id, "--as", "WEB"]);
    bench.refused(
        &["deliver", &id, "--as", "API", saw[0], saw[1]],
        "only WEB may deliver",
    );
    bench.refused(&["deliver", &id, "--as", "WEB"], "blank: --saw");
    bench.refused(
        &["deliver", &id, "--as", "WEB", "--saw", "  "],
        "blank: --saw",
    );
    bench.succeeds(&["deliver", &id, "--as", "WEB", saw[0], saw[1]]);
    bench.refused(
        &["deliver", &id, "--as", "WEB", saw[0], saw[1]],
        "is delivered",
    );
}

#[test]
fn accept_may_carry_the_plan() {
    let bench = Bench::new();
    let id = bench.issued().to_string();
    bench.succeeds(&["accept", &id, "--as", "WEB", "--saw", "plan: one page"]);
    assert!(
        bench
            .succeeds_lines(&["get", &id])
            .contains("plan: one page")
    );
}

#[test]
fn bad_command_lines_are_refused() {
    let bench = Bench::new();
    assert!(bench.succeeds_lines(&[]).contains("cotx issue"));
    bench.refused(&["close", "1"], "unknown command close");
    bench.refused(&["issue", "--force", "x"], "unknown option --force");
    bench.refused(
        &["accept", "1", "--as", "WEB", "--as", "WEB"],
        "given twice",
    );
    bench.refused(&["accept", "1", "--as"], "--as has no value");
    bench.refused(&["issue", "--title", "--uat", "x"], "--title has no value");
    bench.refused(&["accept", "--as", "WEB"], "needs an id");
    bench.refused(&["accept", "one", "--as", "WEB"], "not a ticket id");
    bench.refused(
        &["accept", "1", "2", "--as", "WEB"],
        "unexpected argument 2",
    );
    bench.refused(&["issue", "stray"], "unexpected argument stray");
}

#[test]
fn library_refuses_without_writing() {
    let bench = Bench::new();
    let mut ledger = cotx::open(&bench.db).unwrap();
    let empty = cotx::issue(&mut ledger, &Draft::default());
    assert!(matches!(empty, Err(Error::Refused(_))));
    let absent = cotx::step(&mut ledger, Move::Accept, 99, "WEB", "");
    assert!(matches!(absent, Err(Error::Refused(_))));
    assert_eq!(bench.rows(), 4);
}

#[test]
fn only_one_of_many_processes_accepts_a_ticket() {
    let bench = Bench::new();
    for _ in 0..5 {
        let id = bench.issued();
        let before = bench.rows();
        let gate = bench.sql();
        gate.execute_batch("BEGIN IMMEDIATE").unwrap();
        let racers: Vec<Child> = (0..8)
            .map(|_| {
                bench
                    .command(&["accept", &id, "--as", "WEB"])
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .spawn()
                    .unwrap()
            })
            .collect();
        thread::sleep(Duration::from_millis(400));
        gate.execute_batch("COMMIT").unwrap();
        let outputs: Vec<Output> = racers
            .into_iter()
            .map(|racer| racer.wait_with_output().unwrap())
            .collect();
        let (won, lost): (Vec<_>, Vec<_>) =
            outputs.iter().partition(|output| output.status.success());
        assert_eq!(won.len(), 1);
        assert_eq!(lost.len(), 7);
        for output in lost {
            let line = text(&output.stderr);
            assert!(line.contains("is accepted"), "{line}");
        }
        assert_eq!(bench.rows(), before + 1);
    }
}
