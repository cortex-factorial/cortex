mod common;

use std::fs;
use std::io::Write;
use std::process::{Command, Output, Stdio};

use common::*;
use cotx::{Note, Page};

const LOG: [&str; 9] = [
    "log",
    "--as",
    "WEB",
    "--in",
    "site/home",
    "--kind",
    "fact",
    "--title",
    "menu is cached",
];

#[test]
fn log_writes_three_kinds_and_said_only_from_the_library() {
    let bench = Bench::new();
    for kind in ["decision", "fact", "incident"] {
        let id = note(&bench, kind, "a/b", "t", "b");
        let shown = bench.succeeds_lines(&["get", &id]);
        assert!(
            shown.contains(&format!("WEB  {kind}  a/b\nt\nb")),
            "{shown}"
        );
    }
    let mut said = LOG;
    said[6] = "said";
    bench.refused(&said, "decision, fact or incident");
    let mut ledger = cotx::open(&bench.db).unwrap();
    let page = Page {
        room: "WEB",
        path: "a/b",
        title: "owner",
        body: "ทำต่อ",
    };
    let id = cotx::log(&mut ledger, Note::Said, &page).unwrap();
    let shown = cotx::get(&ledger, &[id.to_string()], false).unwrap();
    assert!(shown.contains("  said  ") && shown.contains("ทำต่อ"));
}

#[test]
fn log_and_set_refusals() {
    let bench = Bench::new();
    bench.refused(&["log"], "--kind must be decision, fact or incident");
    bench.refused(&["log", "--kind", "fact"], "blank: --as, --in, --title");
    let mut stranger = LOG;
    stranger[2] = "NOPE";
    bench.refused(&stranger, "no room NOPE");
    for path in ["/a", "a/", "a//b", "a/ b"] {
        let mut args = LOG;
        args[4] = path;
        bench.refused(&args, "empty or space-edged part");
    }
    let long: &str = &"ก".repeat(201);
    let mut args = LOG;
    args[8] = long;
    bench.refused(&args, "201 characters");
    let tail = ["--as", "ORC", "--in", "a", "--title", "t"];
    for key in ["plain", "rule:", "note:x", "rule:a b"] {
        let mut args = vec!["set", key];
        args.extend(tail);
        bench.refused(&args, "is not one");
    }
    let secret = format!("rule:ghp_{}", "a1".repeat(12));
    let mut args = vec!["set", &secret];
    args.extend(tail);
    bench.refused(&args, "looks like a secret");
    bench.refused(&["set", "--as", "ORC"], "needs an id, key or words");
    bench.refused(&["set", "rule:x"], "blank: --as, --in, --title");
    bench.refused(
        &["set", "rule:x", "--as", "NOPE", "--in", "a", "--title", "t"],
        "no room NOPE",
    );
    bench.refused(
        &[
            "set", "room:NEW", "--as", "OTHER", "--in", "a", "--title", "t",
        ],
        "no room OTHER",
    );
}

#[test]
fn only_the_orchestrator_makes_a_room() {
    let bench = Bench::new();
    let args = |key: &'static str, room: &'static str| {
        [
            "set",
            key,
            "--as",
            room,
            "--in",
            "home/room",
            "--title",
            "New room",
        ]
    };
    bench.refused(&args("room:NEW", "NEW"), "no room NEW");
    bench.refused(
        &args("room:NEW", "WEB"),
        "refused: only ORC may set room:NEW, not WEB",
    );
    bench.refused(&args("room:cotx", "cotx"), "no room cotx");
    assert!(
        bench
            .succeeds(&args("room:NEW", "ORC"))
            .ends_with("set room:NEW")
    );
    bench.succeeds(&issue_with("--to", "NEW"));
}

#[test]
fn the_newest_row_of_a_key_counts_and_the_older_are_history() {
    let bench = Bench::new();
    let first = id_of(&set(&bench, "rule:tone", "one", "old words"));
    let second = id_of(&set(&bench, "rule:tone", "two", "middle words"));
    let third = id_of(&set(&bench, "rule:tone", "three", "new words"));
    let newest = bench.succeeds_lines(&["get", "rule:tone"]);
    assert!(newest.contains("three\nkey: rule:tone"), "{newest}");
    assert!(newest.contains(&format!("2 older, the last of them: cotx get {second}")));
    assert!(!newest.contains("replaced by"));
    let oldest = bench.succeeds_lines(&["get", &first]);
    assert!(oldest.contains(&format!("replaced by {third}")), "{oldest}");
    assert!(!oldest.contains("older"));
    let found = bench.succeeds_lines(&["find", "words"]);
    assert!(found.starts_with("1 found") && found.contains("new words"));
}

#[test]
fn get_shows_a_ticket_with_state_and_steps_and_cuts_long_text() {
    let bench = Bench::new();
    let long: &'static str = "ย".repeat(1600).leak();
    let mut args = ISSUE.to_vec();
    args.extend(["--body", long]);
    let id = id_of(&bench.succeeds(&args));
    bench.succeeds(&["accept", &id, "--as", "WEB"]);
    let step = id_of_step(&bench);
    bench.succeeds(&["wait", &id, "--as", "WEB", "--saw", "a password from you"]);
    let shown = bench.succeeds_lines(&["get", &id]);
    assert!(shown.contains("to: WEB  state: waiting\nuat: menu opens"));
    assert!(shown.contains("accept  \n") && shown.contains("wait  a password from you"));
    assert!(shown.contains(&format!("100 characters more: cotx get {id} --all")));
    assert!(!shown.contains(long));
    let whole = bench.succeeds_lines(&["get", &id, "--all"]);
    assert!(whole.contains(long) && !whole.contains("characters more"));
    let shown = bench.succeeds_lines(&["get", &step]);
    assert!(shown.contains(&format!("step of ticket {id}")), "{shown}");
    bench.refused(&["get", "999"], "no row or key 999");
    bench.refused(&["get", "rule:none"], "no row or key rule:none");
    bench.refused(&["get"], "needs an id");
    bench.refused(&["get", "998", "999"], "no row or key 998");
}

fn id_of_step(bench: &Bench) -> String {
    let id: i64 = bench
        .sql()
        .query_row("SELECT max(id) FROM log", [], |row| row.get(0))
        .unwrap();
    id.to_string()
}

#[test]
fn help_lists_every_command_briefly() {
    let bench = Bench::new();
    let help = bench.succeeds_lines(&["help"]);
    assert_eq!(help, bench.succeeds_lines(&[]));
    assert!(help.chars().count() <= 1200);
    for word in [
        "issue", "accept", "deliver", "check", "reject", "wait", "cancel", "log", "set", "retire",
        "get", "ls", "find", "me", "help",
    ] {
        assert!(help.contains(word), "{word}");
    }
    bench.refused(&["help", "x"], "unknown command x");
}

#[test]
fn help_is_given_for_h_and_for_one_command() {
    let bench = Bench::new();
    let help = bench.succeeds_lines(&["help"]);
    for args in [["-h"], ["--help"]] {
        assert_eq!(bench.succeeds_lines(&args), help);
    }
    for args in [
        &["find", "--help"][..],
        &["find", "words", "-h"],
        &["help", "find"],
    ] {
        let one = bench.succeeds_lines(args);
        assert!(
            one.starts_with("cotx find ") && one.lines().count() == 1,
            "{args:?}: {one}"
        );
    }
    let logged = bench.succeeds_lines(&["help", "log"]);
    assert!(
        logged.starts_with("cotx log ") && logged.lines().count() == 1,
        "{logged}"
    );
    let moved = bench.succeeds_lines(&["reject", "--help"]);
    assert!(
        moved.starts_with("cotx deliver|check|reject|cancel "),
        "{moved}"
    );
    assert_eq!(moved.lines().count(), 1, "{moved}");
    let before = bench.rows();
    bench.succeeds_lines(&["log", "--as", "WEB", "--help"]);
    assert_eq!(bench.rows(), before);
    bench.refused(&["nothing", "--help"], "unknown command nothing");
    bench.refused(&["help", "nothing"], "unknown command nothing");
}

#[test]
fn every_option_of_every_command_is_read() {
    let bench = Bench::new();
    let mut issue = ISSUE.to_vec();
    issue.extend(["--body", "the-body"]);
    let id = id_of(&bench.succeeds(&issue));
    let shown = bench.succeeds_lines(&["get", &id]);
    for part in [
        "  ORC  issue  site/home",
        "Fix the menu",
        "to: WEB",
        "uat: menu opens",
        "the-body",
    ] {
        assert!(shown.contains(part), "{part}: {shown}");
    }
    bench.succeeds(&["accept", &id, "--as", "WEB"]);
    for (name, room) in [("wait", "WEB"), ("deliver", "WEB"), ("reject", "ORC")] {
        let saw = format!("saw-{name}");
        bench.succeeds(&[name, &id, "--as", room, "--saw", &saw]);
        assert!(
            bench
                .succeeds_lines(&["get", &id])
                .contains(&format!("{room}  {name}  {saw}"))
        );
    }
    bench.succeeds(&["deliver", &id, "--as", "WEB", "--saw", "again"]);
    bench.succeeds(&["check", &id, "--as", "ORC", "--saw", "saw-check"]);
    assert!(
        bench
            .succeeds_lines(&["get", &id])
            .contains("ORC  check  saw-check")
    );
    let other = id_of(&bench.succeeds(&ISSUE));
    bench.succeeds(&["cancel", &other, "--as", "ORC", "--saw", "saw-cancel"]);
    assert!(
        bench
            .succeeds_lines(&["get", &other])
            .contains("ORC  cancel  saw-cancel")
    );
    let logged = note(&bench, "incident", "x/y", "log-title", "log-body");
    let shown = bench.succeeds_lines(&["get", &logged]);
    assert!(
        shown.ends_with("WEB  incident  x/y\nlog-title\nlog-body"),
        "{shown}"
    );
    set(&bench, "rule:r", "set-title", "set-body");
    let shown = bench.succeeds_lines(&["get", "rule:r"]);
    assert!(shown.contains("ORC  set  home/rule\nset-title") && shown.ends_with("set-body"));
}

#[test]
fn get_takes_several_keys_and_a_missing_one_costs_one_line() {
    let bench = Bench::new();
    set(&bench, "rule:one", "first rule", "");
    set(&bench, "flow:two", "second flow", "");
    let one = bench.succeeds_lines(&["get", "rule:one"]);
    let two = bench.succeeds_lines(&["get", "flow:two"]);
    let both = bench.succeeds_lines(&["get", "rule:one", "rule:none", "flow:two"]);
    let gone = "refused: no row or key rule:none; try cotx find or cotx ls";
    assert_eq!(
        both,
        format!("== rule:one\n{one}\n\n== rule:none\n{gone}\n\n== flow:two\n{two}")
    );
    let long = "x".repeat(1600);
    let first = note(&bench, "fact", "a", "first", &long);
    let second = note(&bench, "fact", "a", "second", "short");
    let single = bench.succeeds_lines(&["get", &first]);
    assert!(single.starts_with(&format!("{first}  ")) && !single.starts_with("== "));
    let batch = bench.succeeds_lines(&["get", &first, &second, "--all"]);
    assert!(
        batch.contains(&format!("== {first}\n"))
            && batch.contains(&long)
            && batch.contains(&format!("== {second}\n"))
            && batch.contains("short"),
        "{batch}"
    );
}

#[test]
fn a_retired_key_leaves_the_card_find_and_ls_until_it_is_set_again() {
    let bench = Bench::new();
    let old = id_of(&set(&bench, "rule:WEB/old", "Old habit", "say moo"));
    set(&bench, "rule:WEB/permission", "permission", "may: read");
    let retire = |key, room| ["retire", key, "--as", room, "--why", "not true now"];
    bench.refused(
        &retire("rule:WEB/old", "API"),
        "only WEB or ORC may retire rule:WEB/old, not API",
    );
    bench.refused(&["retire", "rule:WEB/old", "--as", "WEB"], "--why");
    bench.refused(&retire("rule:none", "ORC"), "no key rule:none");
    bench.refused(&retire("hooks:left", "ORC"), "is not one");
    for (key, room) in [
        ("room:API", "ORC"),
        ("rule:WEB/permission", "ORC"),
        ("rule:WEB/permission", "WEB"),
    ] {
        bench.refused(&retire(key, room), "cannot be retired");
    }
    assert!(
        bench
            .succeeds_lines(&["me", "--as", "WEB"])
            .contains("say moo")
    );
    let gone = id_of(&bench.succeeds(&retire("rule:WEB/old", "WEB")));
    let card = bench.succeeds_lines(&["me", "--as", "WEB"]);
    assert!(!card.contains("rule:WEB/old"), "{card}");
    for words in ["moo", "habit", "not true now", "WEB/old"] {
        let found = bench.succeeds_lines(&["find", words]);
        assert!(found.starts_with("nothing has all"), "{words}: {found}");
    }
    let listed = bench.succeeds_lines(&["ls", "home/rule"]);
    assert_eq!(listed.lines().count(), 2, "{listed}");
    let tree = bench.succeeds_lines(&["ls", "home"]);
    assert!(tree.contains("rule/  1"), "{tree}");
    let shown = bench.succeeds_lines(&["get", "rule:WEB/old"]);
    assert!(
        shown.starts_with(&format!("{gone}  2"))
            && shown.contains("  WEB  retire  home/rule")
            && shown.contains("\nretired; cotx set brings it back")
            && shown.ends_with("why: not true now"),
        "{shown}"
    );
    let before = bench.succeeds_lines(&["get", &old]);
    assert!(before.contains(&format!("replaced by {gone}")), "{before}");
    bench.refused(&retire("rule:WEB/old", "WEB"), "already retired");
    set(&bench, "rule:WEB/old", "Old habit", "say moo again");
    assert!(
        bench
            .succeeds_lines(&["me", "--as", "WEB"])
            .contains("say moo again")
    );
    assert!(
        bench
            .succeeds_lines(&["find", "moo"])
            .starts_with("1 found")
    );
}

fn fed(bench: &Bench, args: &[&str], input: &[u8]) -> Output {
    let mut child = bench
        .command(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}

fn body_of(bench: &Bench, id: &str) -> String {
    bench
        .sql()
        .query_row("SELECT body FROM log WHERE id = ?1", [id], |row| row.get(0))
        .unwrap()
}

#[test]
fn a_body_comes_from_a_file_or_standard_input_and_is_masked() {
    let bench = Bench::new();
    let file = bench.folder.join("note.txt");
    fs::write(
        &file,
        "\u{feff}บรรทัดแรก\r\n--second\r\npassword: hunter2hunter\r\n",
    )
    .unwrap();
    let file = file.display().to_string();
    let wanted = "บรรทัดแรก\n--second\npassword: [masked]";
    let log = [
        "log", "--as", "WEB", "--in", "a", "--kind", "fact", "--title", "t",
    ];
    let set = [
        "set",
        "rule:WEB/x",
        "--as",
        "WEB",
        "--in",
        "a",
        "--title",
        "t",
    ];
    for start in [&ISSUE[..], &log[..], &set[..]] {
        let mut args = start.to_vec();
        args.extend(["--body-file", &file]);
        let line = bench.succeeds(&args);
        let id: String = bench
            .sql()
            .query_row("SELECT max(id) FROM log", [], |row| row.get::<_, i64>(0))
            .unwrap()
            .to_string();
        assert_eq!(body_of(&bench, &id), wanted, "{line}");
    }
    let mut args = log.to_vec();
    args.extend(["--body", "-"]);
    let output = fed(
        &bench,
        &args,
        "from stdin\r\nkey sk-ant-abcdefgh1234\r\n".as_bytes(),
    );
    assert!(output.status.success(), "{}", text(&output.stderr));
    let id = id_of(&text(&output.stdout));
    assert_eq!(body_of(&bench, &id), "from stdin\nkey [masked]");
    let before = bench.rows();
    for (input, expected) in [
        (&b""[..], "is empty"),
        (&b"\xff\xfeh\x00"[..], "is not UTF-8 text"),
    ] {
        let output = fed(&bench, &args, input);
        assert!(text(&output.stderr).contains(expected), "{expected}");
    }
    assert_eq!(bench.rows(), before);
    args = log.to_vec();
    args.extend(["--body", "a", "--body-file", &file]);
    bench.refused(&args, "not both");
    let large = bench.folder.join("large.txt");
    fs::write(&large, "x".repeat(1_000_001)).unwrap();
    for (path, expected) in [
        (large, "more than 1000000 bytes"),
        (bench.folder.join("none.txt"), "cannot read"),
        (bench.folder.clone(), "is not a file"),
    ] {
        let path = path.display().to_string();
        let mut args = log.to_vec();
        args.extend(["--body-file", &path]);
        bench.refused(&args, expected);
    }
    bench.refused(&["get", "1", "--body-file", &file], "unknown option");
}

#[test]
fn a_body_file_the_deny_list_covers_is_not_read() {
    let bench = Bench::new();
    let home = bench.folder.join("user");
    let write = |name: &str| {
        let path = bench.folder.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "plain words").unwrap();
        path.display().to_string()
    };
    let read = |path: &str| {
        bench
            .command(&[
                "log",
                "--as",
                "WEB",
                "--in",
                "a",
                "--kind",
                "fact",
                "--title",
                "t",
                "--body-file",
                path,
            ])
            .env("USERPROFILE", &home)
            .env("HOME", &home)
            .output()
            .unwrap()
    };
    let refused = |path: &str| {
        let before = bench.rows();
        let output = read(path);
        let line = text(&output.stderr);
        assert!(line.contains("deny list covers"), "{path}: {line}");
        assert!(!line.contains("plain words"));
        assert_eq!(bench.rows(), before, "{path}");
    };
    for name in [
        ".env",
        "app/.env.production",
        "app/.ENV.local",
        "keys/server.pem",
        "a.key",
        "id_rsa",
        "credentials.json",
        ".git-credentials",
        "user/.ssh/config",
        "user/.aws/deep/er",
    ] {
        refused(&write(name));
    }
    write("app/x.txt");
    refused(&format!("{}/app/../.env", bench.folder.display()));
    for name in [".env.example", "environment.txt", "user/notes.txt"] {
        let output = read(&write(name));
        assert!(output.status.success(), "{name}: {}", text(&output.stderr));
    }
    write("praxis/departments/core/deny.json");
    fs::write(
        bench.folder.join("praxis/departments/core/deny.json"),
        r#"["Read(custom.secret)","Read(//**/private/**)","Bash(rm:*)"]"#,
    )
    .unwrap();
    for name in ["deep/custom.secret", "private/a/b.txt", ".env"] {
        refused(&write(name));
    }
    if cfg!(windows) {
        refused(&format!("{}::$DATA", write("id_dsa")));
        let link = bench.folder.join("harmless");
        let made = Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .arg(&link)
            .arg(home.join(".ssh"))
            .output()
            .unwrap();
        assert!(made.status.success(), "{}", text(&made.stderr));
        refused(&link.join("config").display().to_string());
        fs::remove_dir(link).unwrap();
    }
}
