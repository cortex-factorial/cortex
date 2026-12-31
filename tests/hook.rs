mod common;

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant, SystemTime};

use common::*;
use cotx::{Entry, Kind, Note, Page};
use rusqlite::Connection;

const UNDER_THE_HOOK_LIMIT: Duration = Duration::from_secs(25);

struct Home {
    bench: Bench,
    ledger: PathBuf,
}

fn quoted(text: &str) -> String {
    let text = text.replace('\\', "\\\\").replace('"', "\\\"");
    format!("\"{}\"", text.replace('\n', "\\n"))
}

impl Home {
    fn new() -> Home {
        let bench = Bench::new();
        fs::create_dir(bench.folder.join(".cotx")).unwrap();
        let ledger = bench.folder.join(".cotx").join("ledger.db");
        cotx::create(&ledger).unwrap();
        let home = Home { bench, ledger };
        home.room("WEB", "projects/web");
        home.room("LIVE", "projects/web-live");
        home.room("SUB", "projects/web/sub");
        home
    }

    fn room(&self, room: &str, path: &str) {
        let key = format!("room:{room}");
        let entry = Entry {
            room,
            kind: Kind::Setting { key: &key },
            path,
            title: room,
            body: "",
        };
        cotx::put(&cotx::open(&self.ledger).unwrap(), &entry).unwrap();
    }

    fn at(&self, path: &str) -> String {
        format!("{}/{path}", self.bench.folder.display())
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut command = self.bench.command(args);
        command.env("COTX_DB", &self.ledger);
        command
    }

    fn feed(&self, mut command: Command, input: &str) -> Output {
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    }

    fn hook(&self, event: &str, input: &str) -> (String, String) {
        let output = self.feed(self.command(&["hook", event]), input);
        assert_eq!(output.status.code(), Some(0), "{event} {input}");
        (text(&output.stdout), text(&output.stderr))
    }

    fn start(&self, folder: &str, session: &str) -> String {
        let input = format!(
            "{{\"cwd\":{},\"session_id\":{},\"source\":\"startup\"}}",
            quoted(&self.at(folder)),
            quoted(session)
        );
        let (out, err) = self.hook("start", &input);
        assert_eq!(err, "");
        out
    }

    fn input(&self, folder: &str, prompt: &str) -> String {
        format!(
            "{{\"cwd\":{},\"session_id\":\"s-1\",\"prompt\":{}}}",
            quoted(&self.at(folder)),
            quoted(prompt)
        )
    }

    fn say(&self, folder: &str, prompt: &str) {
        let done = self.hook("say", &self.input(folder, prompt));
        assert_eq!(done, (String::new(), String::new()));
    }

    fn said(&self) -> Vec<(String, String, String)> {
        let ledger = Connection::open(&self.ledger).unwrap();
        let mut rows = ledger
            .prepare("SELECT room, title, body FROM log WHERE kind = 'said' ORDER BY id")
            .unwrap();
        rows.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    }

    fn inside(&self, folder: &str) -> Vec<PathBuf> {
        let folder = self.bench.folder.join(".cotx").join(folder);
        if folder.is_dir() {
            files(&folder)
        } else {
            Vec::new()
        }
    }

    fn holds(&self, needle: &str) -> bool {
        fn search(folder: &Path, needle: &[u8]) -> bool {
            files(folder).iter().any(|path| {
                if path.is_dir() {
                    search(path, needle)
                } else {
                    fs::read(path)
                        .unwrap_or_default()
                        .windows(needle.len())
                        .any(|part| part == needle)
                }
            })
        }
        search(&self.bench.folder, needle.as_bytes())
    }

    fn locked(&self) -> Connection {
        let holder = Connection::open(&self.ledger).unwrap();
        holder.execute_batch("BEGIN EXCLUSIVE").unwrap();
        holder
    }
}

#[test]
fn start_prints_what_me_prints_and_keeps_the_room() {
    let home = Home::new();
    let shown = home.start("projects/web", "ab12-CD34");
    assert_eq!(
        shown.trim_end(),
        text(
            &home
                .command(&["me", "--as", "WEB"])
                .output()
                .unwrap()
                .stdout
        )
        .trim_end()
    );
    assert!(shown.starts_with("WEB: WEB"));
    let kept = home.bench.folder.join(".cotx/chats/ab12-CD34");
    assert_eq!(fs::read_to_string(kept).unwrap(), "WEB");
}

#[test]
fn the_room_is_the_one_with_the_nearest_folder() {
    let home = Home::new();
    for (folder, room) in [
        ("projects/web", "WEB"),
        ("projects/web/", "WEB"),
        ("projects/web/deep/down", "WEB"),
        ("projects/web/sub/x", "SUB"),
        ("projects/web-live/tester", "LIVE"),
        ("projects\\web\\sub", "SUB"),
    ] {
        assert!(
            home.start(folder, "s-1").starts_with(&format!("{room}: ")),
            "{folder}"
        );
    }
    if cfg!(windows) {
        assert!(home.start("PROJECTS/Web", "s-1").starts_with("WEB: "));
    }
    let mut command = home.command(&["hook", "start"]);
    command.env("CLAUDE_PROJECT_DIR", home.at("projects/web-live"));
    let output = home.feed(command, &home.input("projects/web", "x"));
    assert!(text(&output.stdout).starts_with("LIVE: "));
    home.room("WEB", "elsewhere");
    assert_eq!(home.start("projects/web", "s-2"), "");
    assert!(home.start("elsewhere", "s-2").starts_with("WEB: "));
}

#[test]
fn outside_every_room_nothing_is_printed_or_written() {
    let home = Home::new();
    let before = fs::read(&home.ledger).unwrap();
    for folder in ["projects", "projects/we", "projects/web-other", ""] {
        assert_eq!(home.start(folder, "s-1"), "");
        home.say(folder, "not for any room");
    }
    assert_eq!(fs::read(&home.ledger).unwrap(), before);
    assert_eq!(home.inside(""), std::slice::from_ref(&home.ledger));
}

#[test]
fn say_writes_the_owners_words_and_prints_nothing() {
    let home = Home::new();
    let prompt = format!("แก้เมนู\n\"ด่วน\" {}", "ก".repeat(300));
    home.say("projects/web/sub", &prompt);
    home.say("projects/web", "   \n ");
    let said = home.said();
    assert_eq!(said.len(), 1);
    let (room, title, body) = &said[0];
    assert_eq!((room.as_str(), body), ("SUB", &prompt));
    assert_eq!(title.chars().count(), 200);
    assert!(prompt.starts_with(title));
    assert!(home.inside("waiting").is_empty());
}

#[test]
fn a_subagents_prompt_is_not_the_owners() {
    let home = Home::new();
    let input =
        home.input("projects/web", "do the thing")
            .replacen('{', "{\"agent_id\":\"a1\",", 1);
    assert_eq!(home.hook("say", &input), (String::new(), String::new()));
    assert!(home.said().is_empty());
}

#[test]
fn a_notice_of_the_program_is_not_the_owners() {
    let home = Home::new();
    home.say("projects/web", "<task-notification>\n<task-id>b1</task-id>");
    assert!(home.said().is_empty());
    home.say("projects/web", "what is a <task-notification>?");
    assert_eq!(home.said().len(), 1);
}

#[test]
fn secrets_are_masked_before_the_title_is_cut() {
    let home = Home::new();
    let key = format!("sk-{}", "a1B2".repeat(10));
    home.say("projects/web", &format!("{} {key}", "x".repeat(190)));
    assert!(!home.holds("sk-a1B2"));
    assert!(home.said()[0].2.ends_with("[masked sk-…]"));
}

#[test]
fn a_hook_that_cannot_do_its_work_exits_zero_and_says_why() {
    let home = Home::new();
    let good = home.input("projects/web", "hello");
    let cases = [
        ("say", ""),
        ("say", "{"),
        ("say", "not json"),
        ("say", "[]"),
        ("say", "{\"cwd\":\"x\"}"),
        ("say", "{\"prompt\":\"x\"}"),
        ("say", "{\"cwd\":5,\"prompt\":\"x\"}"),
        ("start", "{\"cwd\":\"x\"}"),
        ("stop", good.as_str()),
    ];
    for (event, input) in cases {
        let (out, err) = home.hook(event, input);
        assert_eq!(out, "", "{event} {input}");
        assert_eq!(err.lines().count(), 1, "{event} {input}: {err}");
    }
    for args in [vec!["hook"], vec!["hook", "say", "more"]] {
        let output = home.feed(home.command(&args), &good);
        assert_eq!(output.status.code(), Some(0));
        assert!(output.stdout.is_empty() && !output.stderr.is_empty());
    }
    assert!(home.said().is_empty());
    for db in [
        home.bench.folder.join("no/where/ledger.db"),
        home.bench.folder.clone(),
    ] {
        for event in ["start", "say"] {
            let mut command = home.command(&["hook", event]);
            command.env("COTX_DB", &db);
            let output = home.feed(command, &good);
            assert_eq!(output.status.code(), Some(0));
            assert!(output.stdout.is_empty() && !output.stderr.is_empty());
        }
    }
    assert!(!home.bench.folder.join("no").exists());
}

#[test]
fn words_wait_while_the_ledger_is_locked_and_start_puts_them_back_in_order() {
    let home = Home::new();
    let secret = ["Zq9", "xW7", "Unique"].concat();
    let holder = home.locked();
    for prompt in ["first", &format!("second password={secret}")] {
        let started = Instant::now();
        let (out, err) = home.hook("say", &home.input("projects/web", prompt));
        let waited = started.elapsed();
        assert!(waited < UNDER_THE_HOOK_LIMIT, "{waited:?}");
        assert_eq!(out, "");
        assert!(err.contains("locked"), "{err}");
    }
    assert_eq!(home.inside("waiting").len(), 2);
    assert!(!home.holds(&secret));
    drop(holder);
    home.say("projects/web", "third");
    assert_eq!(home.said().len(), 1);
    assert_eq!(home.inside("waiting").len(), 2);
    home.start("projects/web", "s-1");
    let said = home.said();
    let titles: Vec<&str> = said.iter().map(|row| row.1.as_str()).collect();
    assert_eq!(titles, ["third", "first", "second password=[masked]"]);
    assert_eq!(said[0].2, "third");
    assert!(said[1].2.starts_with("first\n(said 2") && said[1].2.ends_with("Z)"));
    assert!(home.inside("waiting").is_empty());
}

#[test]
fn a_read_only_or_absent_ledger_parks_and_the_next_start_puts_back() {
    let home = Home::new();
    let writable = fs::metadata(&home.ledger).unwrap().permissions();
    let mut locked = writable.clone();
    locked.set_readonly(true);
    fs::set_permissions(&home.ledger, locked).unwrap();
    let (out, err) = home.hook("say", &home.input("projects/web", "while read only"));
    assert!(out.is_empty() && !err.is_empty());
    let (out, err) = home.hook("start", &home.input("projects/web", "x"));
    assert!(out.starts_with("WEB: ") && !err.is_empty());
    assert_eq!(home.inside("waiting").len(), 1);
    fs::set_permissions(&home.ledger, writable).unwrap();
    let away = home.bench.folder.join("away.db");
    fs::rename(&home.ledger, &away).unwrap();
    let (out, err) = home.hook("say", &home.input("projects/web", "while absent"));
    assert!(out.is_empty() && err.contains("no ledger"), "{err}");
    fs::rename(&away, &home.ledger).unwrap();
    home.say("nowhere", "outside");
    assert_eq!(home.inside("waiting").len(), 2);
    fs::write(home.bench.folder.join(".cotx/waiting/1.tmp"), "half").unwrap();
    home.start("projects/web", "s-1");
    let said = home.said();
    assert_eq!(said.len(), 2);
    assert_eq!(said[0].1, "while read only");
    assert_eq!(said[1].1, "while absent");
    assert_eq!(home.inside("waiting").len(), 1);
}

#[test]
fn parked_words_from_outside_any_room_are_dropped() {
    let home = Home::new();
    let holder = home.locked();
    home.hook("say", &home.input("nowhere", "private"));
    drop(holder);
    assert_eq!(home.inside("waiting").len(), 1);
    home.start("projects/web", "s-1");
    assert!(home.said().is_empty());
    assert!(home.inside("waiting").is_empty());
}

#[test]
fn chats_at_once_lose_nothing() {
    let home = Home::new();
    for round in 0..4 {
        let holder = (round % 2 == 1).then(|| home.locked());
        let prompts: Vec<String> = (0..8).map(|n| format!("round {round} say {n}")).collect();
        std::thread::scope(|scope| {
            for prompt in &prompts {
                let home = &home;
                scope.spawn(move || home.hook("say", &home.input("projects/web", prompt)));
            }
            if let Some(holder) = holder {
                std::thread::sleep(Duration::from_millis(500));
                drop(holder);
            }
        });
        home.start("projects/web", "s-1");
        let said = home.said();
        for prompt in &prompts {
            let count = said.iter().filter(|row| row.1 == *prompt).count();
            assert_eq!(count, 1, "{prompt}");
        }
        assert!(home.inside("waiting").is_empty());
    }
}

#[test]
fn start_stays_under_the_cut_of_claude_code() {
    let home = Home::new();
    let ledger = cotx::open(&home.ledger).unwrap();
    let title = "ก".repeat(200);
    for number in 0..90 {
        let kind = ["rule", "flow", "skill"][number % 3];
        let key = format!("{kind}:{}{number}", "n".repeat(100));
        let entry = Entry {
            room: "WEB",
            kind: Kind::Setting { key: &key },
            path: "home/rule",
            title: &title,
            body: "",
        };
        cotx::put(&ledger, &entry).unwrap();
    }
    let shown = home.start("projects/web", "s-1").chars().count();
    assert!((9_000..10_000).contains(&shown), "{shown}");
}

#[test]
fn a_command_as_another_room_is_refused_in_a_known_chat() {
    let home = Home::new();
    home.start("projects/web", "chat-1");
    let run = |session: &str, args: &[&str]| -> Output {
        home.command(args)
            .env("CLAUDE_CODE_SESSION_ID", session)
            .output()
            .unwrap()
    };
    let log = |room: &'static str| {
        [
            "log", "--as", room, "--in", "a", "--kind", "fact", "--title", "t",
        ]
    };
    let before = fs::read(&home.ledger).unwrap();
    for args in [
        &log("LIVE")[..],
        &["accept", "1", "--as", "LIVE"],
        &[
            "set",
            "room:LIVE",
            "--as",
            "LIVE",
            "--in",
            "a",
            "--title",
            "t",
        ],
    ] {
        let output = run("chat-1", args);
        assert_eq!(output.status.code(), Some(1), "{args:?}");
        assert_eq!(
            text(&output.stderr).trim_end(),
            "refused: this chat is WEB, not LIVE"
        );
    }
    assert_eq!(fs::read(&home.ledger).unwrap(), before);
    assert!(run("chat-1", &["me", "--as", "LIVE"]).status.success());
    assert!(run("chat-1", &log("WEB")).status.success());
    assert!(run("chat-2", &log("LIVE")).status.success());
    assert!(run("", &log("LIVE")).status.success());
    assert!(run("../chats/chat-1", &log("LIVE")).status.success());
    assert!(run("chat-1", &["ls"]).status.success());
    assert!(text(&run("chat-1", &["me"]).stdout).starts_with("WEB: "));
    assert_eq!(run("chat-9", &["me"]).status.code(), Some(1));
}

#[test]
fn a_session_id_that_is_no_file_name_is_not_kept() {
    let home = Home::new();
    for session in ["", "../up", "a/b", "a\\b", "x.y", "c d"] {
        assert!(home.start("projects/web", session).starts_with("WEB: "));
    }
    assert!(home.inside("chats").is_empty());
    assert!(!home.bench.folder.join(".cotx/up").exists());
}

fn keep(ledger: &Connection, by: &str, key: &str, title: &str, body: &str) {
    let entry = Entry {
        room: by,
        kind: Kind::Setting { key },
        path: "home/rule",
        title,
        body,
    };
    cotx::put(ledger, &entry).unwrap();
}

fn wait_for_web(ledger: &Connection, title: &str) {
    let entry = Entry {
        room: "LIVE",
        kind: Kind::Issue {
            receiver: "WEB",
            uat: "u",
        },
        path: "projects/web",
        title,
        body: "",
    };
    cotx::put(ledger, &entry).unwrap();
}

fn lines_with(card: &str, part: &str) -> usize {
    card.lines().filter(|line| line.starts_with(part)).count()
}

#[test]
fn a_full_card_keeps_the_most_needed_and_counts_the_rest() {
    let home = Home::new();
    let ledger = cotx::open(&home.ledger).unwrap();
    for number in 0..12 {
        wait_for_web(&ledger, &format!("ticket {number:02}"));
    }
    for number in 0..20 {
        let key = format!("rule:shared{number:02}");
        keep(&ledger, "cotx", &key, &"s".repeat(200), "");
    }
    keep(&ledger, "cotx", "rule:WEB/permission", "p", "may: read");
    keep(&ledger, "cotx", "rule:WEB/shipped", "t", "a room rule");
    for number in 0..150 {
        let key = format!("rule:owner{number:03}");
        let title = format!("กฎเจ้าของข้อ {number} {}", "ก้ำ".repeat(20));
        keep(&ledger, "WEB", &key, &title, "");
    }
    let huge = format!("HUGE {}", "ยาว😀".repeat(5000));
    keep(&ledger, "WEB", "rule:WEB/huge", "h", &huge);
    let card = home.start("projects/web", "s-1");
    let length = card.chars().count();
    assert!((9_000..=9_900).contains(&length), "{length}");
    assert!(card.contains("rule:WEB/permission  may: read"), "{card}");
    let cut = card
        .lines()
        .find(|line| line.starts_with("rule:WEB/huge  HUGE "))
        .unwrap();
    assert!(cut.chars().count() < 1_000, "{cut}");
    assert!(cut.ends_with("… cotx get rule:WEB/huge --all"), "{cut}");
    assert_eq!(card.matches("-> accept").count(), 8);
    let at = |part: &str| card.find(part).unwrap_or_else(|| panic!("{part}: {card}"));
    assert!(at("rule:WEB/permission") < at("rule:WEB/huge"));
    assert!(at("rule:WEB/huge") < at("rule:owner149"));
    assert!(at("rule:owner149") < at("rule:owner148"));
    assert!(!card.contains("rule:owner000"));
    let owners = 150 - lines_with(&card, "rule:owner");
    let last = card.lines().last().unwrap();
    for part in [
        "tickets 4".to_string(),
        format!("added or changed rules {owners}"),
        "shared rules 20".into(),
        "cotx me --as WEB".into(),
    ] {
        assert!(last.contains(&part), "{part}: {last}");
    }
    let whole = text(
        &home
            .command(&["me", "--as", "WEB"])
            .output()
            .unwrap()
            .stdout,
    );
    for line in card.lines().rev().skip(1).filter(|line| *line != cut) {
        assert!(whole.lines().any(|full| full == line), "{line}");
    }
    assert_eq!(lines_with(&whole, "rule:owner"), 150);
    assert_eq!(lines_with(&whole, "rule:shared"), 20);
    assert_eq!(whole.matches("-> accept").count(), 12);
    assert!(whole.contains("rule:WEB/shipped  a room rule"));
    assert!(whole.contains(&"ยาว😀".repeat(5000)));
}

#[test]
fn a_replaced_rule_shows_its_newest_text_and_counts_as_changed() {
    let home = Home::new();
    let ledger = cotx::open(&home.ledger).unwrap();
    keep(&ledger, "cotx", "rule:aaa", "shipped text", "");
    keep(&ledger, "cotx", "rule:bbb", "another shipped text", "");
    keep(&ledger, "WEB", "rule:zzz", "first owner text", "");
    for word in ["second", "third"] {
        keep(&ledger, "WEB", "rule:bbb", &format!("{word} text"), "");
    }
    let card = home.start("projects/web", "s-1");
    assert!(
        card.trim_end().ends_with(
            "no ticket waits for you\nrule:bbb  third text\nrule:zzz  first owner text\nrule:aaa  shipped text"
        ),
        "{card}"
    );
}

#[test]
fn a_draft_left_over_an_hour_ago_is_cleared_at_start() {
    let home = Home::new();
    let waiting = home.bench.folder.join(".cotx/waiting");
    fs::create_dir(&waiting).unwrap();
    let long_ago = SystemTime::now() - Duration::from_secs(7_200);
    for name in ["old.tmp", "new.tmp", "old.other"] {
        let file = fs::File::create(waiting.join(name)).unwrap();
        if name.starts_with("old") {
            file.set_modified(long_ago).unwrap();
        }
    }
    home.start("projects/web", "s-1");
    let left: Vec<String> = home
        .inside("waiting")
        .iter()
        .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(left, ["new.tmp", "old.other"]);
}

fn record(home: &Home, room: &str, kind: &str, title: &str) {
    let args = [
        "log", "--as", room, "--in", "projects", "--kind", kind, "--title", title,
    ];
    let output = home.command(&args).output().unwrap();
    assert!(output.status.success(), "{}", text(&output.stderr));
}

#[test]
fn a_card_lists_what_any_room_settled_newest_first() {
    let home = Home::new();
    assert!(!home.start("projects/web", "s-0").contains("settled"));
    record(&home, "LIVE", "fact", "the door code changes on Mondays");
    record(&home, "LIVE", "decision", "a box costs 65");
    record(&home, "LIVE", "decision", "a box costs 70 from May");
    record(&home, "WEB", "incident", "the form lost one order");
    record(&home, "WEB", "fact", "asked: the price / answered: 70");
    home.hook(
        "say",
        &format!(
            r#"{{"session_id":"s-0","cwd":{},"prompt":"words only said"}}"#,
            quoted(&home.at("projects/web"))
        ),
    );
    let card = home.start("projects/web", "s-1");
    let at = |part: &str| card.find(part).unwrap_or_else(|| panic!("{part}: {card}"));
    assert!(at("settled") < at("a box costs 70 from May"));
    assert!(at("a box costs 70 from May") < at("a box costs 65"));
    assert!(at("a box costs 65") < at("the form lost one order"));
    assert!(at("the form lost one order") < at("the door code changes"));
    assert!(!card.contains("answered:"), "{card}");
    assert!(!card.contains("words only said"), "{card}");
    assert!(!card.contains("older not shown"), "{card}");
}

#[test]
fn hundreds_of_settled_lines_drop_the_oldest_and_leave_the_rules() {
    let home = Home::new();
    record(&home, "LIVE", "fact", "the oldest fact");
    let mut ledger = cotx::open(&home.ledger).unwrap();
    for number in 0..300 {
        let title = format!("decision {number:03} {}", "ยาว".repeat(60));
        let page = Page {
            room: "LIVE",
            path: "projects",
            title: &title,
            body: "",
        };
        cotx::log(&mut ledger, Note::Decision, &page).unwrap();
    }
    keep(&ledger, "WEB", "rule:WEB/own", "h", "an own rule");
    let card = home.start("projects/web", "s-1");
    assert!(card.chars().count() <= 9_900);
    assert!(card.contains("rule:WEB/own  an own rule"), "{card}");
    assert!(card.contains("decision 299"), "{card}");
    assert!(!card.contains("decision 000"), "{card}");
    assert!(!card.contains("the oldest fact"), "{card}");
    let shown = card.matches("  decision ").count();
    assert!((10..40).contains(&shown), "{shown}");
    let tail = format!("{} older not shown: cotx find", 301 - shown);
    assert!(card.contains(&tail), "{tail}: {card}");
}
