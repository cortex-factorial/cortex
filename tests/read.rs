mod common;

use common::*;
use cotx::{Draft, Issued, Move, Page};

#[test]
fn ls_goes_one_level_at_a_time_twelve_a_page() {
    let bench = Bench::new();
    for number in 0..15 {
        note(&bench, "fact", "site", &format!("row {number:02}"), "");
    }
    note(&bench, "fact", "site/home", "deep", "");
    note(&bench, "fact", "site/about/team", "deeper", "");
    note(&bench, "fact", "siteother", "not under site", "");
    let id = bench.issued();
    bench.succeeds(&["accept", &id, "--as", "WEB"]);
    let root = bench.succeeds_lines(&["ls"]);
    assert_eq!(root, "the ledger\n  home/  4\n  site/  18\n  siteother/  1");
    let first = bench.succeeds_lines(&["ls", "site/"]);
    let lines: Vec<&str> = first.lines().collect();
    assert_eq!(lines.len(), 14, "{first}");
    assert_eq!(&lines[..3], ["site", "  about/  1", "  home/  2"]);
    assert!(lines[3].ends_with("row 14"));
    assert_eq!(lines[13], "more: cotx ls site --page 2");
    let second = bench.succeeds_lines(&["ls", "site", "--page", "2"]);
    assert_eq!(second.lines().count(), 6, "{second}");
    assert!(second.ends_with("row 00") && !second.contains("more:"));
    assert!(
        bench
            .succeeds_lines(&["ls", "nowhere"])
            .starts_with("nothing at nowhere")
    );
    assert!(
        bench
            .succeeds_lines(&["ls", "site", "--page", "9"])
            .starts_with("nothing at site, page 9")
    );
    for page in ["0", "-1", "x"] {
        bench.refused(&["ls", "--page", page], "is not a page");
    }
    let huge = usize::MAX.to_string();
    assert!(
        bench
            .succeeds_lines(&["ls", "--page", &huge])
            .starts_with("nothing")
    );
    assert!(
        bench
            .succeeds_lines(&["find", "row", "--page", &huge])
            .contains("no page")
    );
}

#[test]
fn find_wants_every_word_in_thai_too_and_short_words_count() {
    let bench = Bench::new();
    note(&bench, "fact", "a", "แก้เมนูหน้าแรก", "ลูกค้าแจ้ง qa");
    note(&bench, "fact", "a", "เมนูหลังบ้าน", "ทีมแจ้ง");
    note(
        &bench,
        "fact",
        "b/c",
        "menu colour",
        "the go button is 100% red",
    );
    let count = |args: &[&str]| -> String {
        let out = bench.succeeds_lines(args);
        out.lines().next().unwrap().to_string()
    };
    assert_eq!(count(&["find", "เมนู"]), "2 found");
    assert_eq!(count(&["find", "เมนู ลูกค้า"]), "1 found");
    assert_eq!(count(&["find", "เมนู qa"]), "1 found");
    assert_eq!(count(&["find", "qa"]), "1 found");
    assert_eq!(count(&["find", "GO"]), "1 found");
    assert_eq!(count(&["find", "MENU red"]), "1 found");
    assert_eq!(count(&["find", "0%"]), "1 found");
    assert_eq!(count(&["find", "_"]).split(' ').next(), Some("nothing"));
    assert_eq!(count(&["find", "menu", "--in", "b"]), "1 found");
    assert_eq!(count(&["find", "menu", "--in", "b/c/"]), "1 found");
    let none = bench.succeeds_lines(&["find", "menu absent", "--in", "a"]);
    assert!(
        none.starts_with("nothing has all of: menu absent") && none.contains("no --in"),
        "{none}"
    );
    let one = bench.succeeds_lines(&["find", "absent"]);
    assert!(one.starts_with("nothing has all of: absent"), "{one}");
    for odd in ["\"", "a\"b c*", "AND OR NOT", "(x", "-", "col:val"] {
        bench.succeeds_lines(&["find", odd]);
    }
    bench.refused(&["find", " "], "no words to find");
    bench.refused(&["find"], "no words to find");
    bench.refused(&["find", "a", "b"], "unexpected argument b");
}

#[test]
fn find_shows_two_whole_decisions_first_five_a_page() {
    let bench = Bench::new();
    for number in 0..9 {
        note(
            &bench,
            "fact",
            "a",
            "deploy deploy",
            &format!("body {number}"),
        );
    }
    let long = format!("deploy {}", "z".repeat(800));
    note(&bench, "decision", "a", "about release", &long);
    let out = bench.succeeds_lines(&["find", "deploy"]);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines[0], "10 found");
    assert!(lines[1].contains("decision  about release  [a]"), "{out}");
    assert!(out.contains("characters more: cotx get"));
    assert!(out.ends_with("\n5 more: add --page 2"), "{out}");
    assert_eq!(out.matches("  fact  ").count(), 4);
    assert_eq!(out.matches("body ").count(), 1);
    let second = bench.succeeds_lines(&["find", "deploy", "--page", "2"]);
    assert_eq!(second.lines().count(), 6, "{second}");
    assert!(!second.contains("body ") && !second.contains("more:"));
}

#[test]
fn find_offers_near_matches_under_a_label_when_no_row_holds_all() {
    let bench = Bench::new();
    let both = note(&bench, "decision", "a", "otp login", "body kept back");
    let one = note(&bench, "fact", "a", "login page", "plain");
    let out = bench.succeeds_lines(&["find", "why login otp"]);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(
        lines[..2],
        [
            "nothing has all of: why login otp",
            "near matches, each holds only some of the words:"
        ],
        "{out}"
    );
    assert!(lines[2].starts_with(&format!("{both}  ")), "{out}");
    assert!(lines[3].starts_with(&format!("{one}  ")), "{out}");
    assert!(lines.len() == 4 && !out.contains("body kept back"), "{out}");
    let exact = bench.succeeds_lines(&["find", "login otp"]);
    assert!(exact.starts_with("1 found") && !exact.contains("near"));
    assert!(!exact.contains("login page"), "{exact}");
    let short = bench.succeeds_lines(&["find", "qa ot"]);
    assert!(short.contains("near matches") && short.contains("otp login"));
    let mixed = bench.succeeds_lines(&["find", "zzzz pa"]);
    assert!(mixed.contains("near matches") && mixed.contains("login page"));
    for number in 0..6 {
        note(&bench, "fact", "a", &format!("login {number}"), "");
    }
    let many = bench.succeeds_lines(&["find", "why login"]);
    assert_eq!(many.lines().count(), 8, "{many}");
    assert!(many.ends_with("\n3 more: add --page 2"), "{many}");
    let none = bench.succeeds_lines(&["find", "zzzz yyyy"]);
    assert!(none.starts_with("nothing has all of") && !none.contains("near"));
}

#[test]
fn a_replaced_text_is_shown_only_when_asked() {
    let bench = Bench::new();
    let old = id_of(&set(&bench, "rule:tone", "friday release", "evening"));
    let new = id_of(&set(&bench, "rule:tone", "tuesday release", "morning"));
    for args in [["find", "release"], ["ls", "home/rule"]] {
        let out = bench.succeeds_lines(&args);
        assert!(out.contains("tuesday") && !out.contains("friday"), "{out}");
        let all = bench.succeeds_lines(&[args[0], args[1], "--old"]);
        let at = |word: &str| all.find(word).unwrap_or_else(|| panic!("{word}: {all}"));
        assert!(at("tuesday") < at("friday"), "{all}");
        let line = all
            .lines()
            .find(|line| line.trim_start().starts_with(&format!("{old}  ")));
        assert!(
            line.unwrap().ends_with(&format!("(replaced by {new})")),
            "{all}"
        );
        assert_eq!(all.matches("replaced by").count(), 1, "{all}");
    }
    assert!(bench.succeeds_lines(&["ls", "home"]).contains("rule/  1"));
    assert!(
        bench
            .succeeds_lines(&["ls", "home", "--old"])
            .contains("rule/  2")
    );
    let gone = bench.succeeds_lines(&["find", "friday evening"]);
    assert!(gone.starts_with("nothing has all of") && !gone.contains("friday release"));
    assert!(
        gone.contains("an older text of a key has them all: add --old"),
        "{gone}"
    );
}

#[test]
fn find_and_ls_narrow_by_kind_and_room() {
    let bench = Bench::new();
    note(&bench, "fact", "a/b", "menu fact", "");
    note(&bench, "decision", "a", "menu choice", "");
    bench.succeeds(&[
        "log", "--as", "API", "--in", "a", "--kind", "fact", "--title", "menu api",
    ]);
    let shown = |args: &[&str]| bench.succeeds_lines(args);
    let found = shown(&["find", "menu", "--kind", "fact"]);
    assert!(
        found.starts_with("2 found") && !found.contains("choice"),
        "{found}"
    );
    let found = shown(&["find", "menu", "--kind", "fact", "--room", "API"]);
    assert!(
        found.starts_with("1 found") && found.contains("menu api"),
        "{found}"
    );
    let near = shown(&["find", "menu absent", "--room", "API"]);
    assert!(
        near.contains("near matches") && !near.contains("menu fact"),
        "{near}"
    );
    let none = shown(&["find", "choice", "--kind", "fact", "--room", "API"]);
    assert!(none.contains("no --kind, no --room"), "{none}");
    assert_eq!(shown(&["ls", "--kind", "decision"]), "the ledger\n  a/  1");
    let listed = shown(&["ls", "a", "--room", "API"]);
    assert_eq!(listed.lines().count(), 2, "{listed}");
    assert!(listed.ends_with("menu api"), "{listed}");
    assert_eq!(shown(&["ls", "--in", "a/b"]), shown(&["ls", "a/b"]));
    for number in 0..13 {
        note(&bench, "incident", "c", &format!("row {number}"), "");
    }
    let page = shown(&["ls", "--in", "c", "--kind", "incident", "--room", "WEB"]);
    assert!(
        page.ends_with("more: cotx ls c --kind incident --room WEB --page 2"),
        "{page}"
    );
    bench.refused(&["ls", "a", "--in", "a"], "a path or --in, not both");
    bench.refused(
        &["find", "menu", "--kind", "note"],
        "--kind note is not one; use decision",
    );
    bench.refused(&["ls", "--kind", " "], "--kind");
    bench.refused(&["ls", "--room", " "], "missing or blank: --room");
}

#[test]
fn thai_written_without_spaces_is_found_by_its_parts_and_titles_come_first() {
    let bench = Bench::new();
    let menu = note(&bench, "fact", "a", "ลูกค้าแจ้งว่าเมนูหน้าแรกเปิดไม่ได้", "");
    note(&bench, "fact", "a", "เครื่องพิมพ์เสีย", "");
    let out = bench.succeeds_lines(&["find", "ลูกค้าแจ้งเมนูเปิดไม่ได้"]);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(
        lines[1], "near matches, each holds only some of the words:",
        "{out}"
    );
    assert!(lines[2].starts_with(&format!("{menu}  ")), "{out}");
    assert_eq!(lines.len(), 3, "{out}");
    let title = note(&bench, "fact", "b", "งบ โฆษณา", "");
    note(&bench, "fact", "b", "newer row", "พูดถึงงบในเนื้อ");
    let out = bench.succeeds_lines(&["find", "งบ"]);
    assert!(
        out.lines()
            .nth(1)
            .unwrap()
            .starts_with(&format!("{title}  ")),
        "{out}"
    );
}

#[test]
fn me_shows_the_room_its_keys_and_only_its_turns() {
    let bench = Bench::new();
    bench.succeeds(&[
        "set",
        "room:WEB",
        "--as",
        "ORC",
        "--in",
        "home/room",
        "--title",
        "Web room",
        "--body",
        "makes pages",
    ]);
    for key in [
        "rule:all",
        "rule:WEB/own",
        "rule:API/other",
        "flow:ship",
        "skill:WEB/css",
    ] {
        set(&bench, key, &format!("title of {key}"), "hidden body");
    }
    set(&bench, "flow:ship", "newer flow", "");
    let out = bench.succeeds_lines(&["me", "--as", "WEB"]);
    assert_eq!(
        out,
        "WEB: Web room\nmakes pages\nno ticket waits for you\nflow:ship  newer flow\nskills: cotx get skill:WEB/<name>\nskill:WEB/css  title of skill:WEB/css\nrule:WEB/own  hidden body\nrule:all  title of rule:all"
    );
    let id = bench.issued();
    let turn = |room: &str| -> String {
        let out = bench.succeeds_lines(&["me", "--as", room]);
        out.lines()
            .find(|line| line.starts_with(&format!("{id}  ")))
            .unwrap_or("")
            .to_string()
    };
    let expect = |web: &str, orc: &str| {
        for (room, next) in [("WEB", web), ("ORC", orc)] {
            let line = turn(room);
            if next.is_empty() {
                assert_eq!(line, "", "{room}");
            } else {
                assert_eq!(line, format!("{id}  Fix the menu  -> {next}"));
            }
        }
    };
    expect("accept", "");
    bench.succeeds(&["accept", &id, "--as", "WEB"]);
    expect("deliver", "");
    bench.succeeds(&["wait", &id, "--as", "WEB", "--saw", "x"]);
    expect("waiting on the owner, then deliver", "");
    bench.succeeds(&["deliver", &id, "--as", "WEB", "--saw", "x"]);
    expect("", "check or reject");
    bench.succeeds(&["check", &id, "--as", "ORC", "--saw", "x"]);
    expect("", "");
    bench.refused(&["me"], "blank: --as");
    bench.refused(&["me", "--as", "NOPE"], "no room NOPE");
}

#[test]
fn me_lists_every_ticket_and_rule() {
    let bench = Bench::new();
    let mut ledger = cotx::open(&bench.db).unwrap();
    let mut ids = Vec::new();
    for number in 0..40 {
        let title = format!("ticket {number:02}");
        let draft = Draft {
            issuer: "ORC",
            receiver: "WEB",
            path: "a/b",
            title: &title,
            uat: "u",
            body: "",
        };
        match cotx::issue(&mut ledger, &draft).unwrap() {
            Issued::New(id) | Issued::Already(id) => ids.push(id),
        }
    }
    cotx::step(&mut ledger, Move::Accept, ids[0], "WEB", "").unwrap();
    for number in 0..100 {
        let page = Page {
            room: "ORC",
            path: "home/rule",
            title: "a rule",
            body: "",
        };
        cotx::set(&mut ledger, &format!("rule:r{number:03}"), &page).unwrap();
    }
    let first = bench.succeeds_lines(&["me", "--as", "WEB"]);
    let count = |part: &str| first.lines().filter(|line| line.contains(part)).count();
    assert_eq!(count("  a rule"), 100, "{first}");
    assert!(!first.contains(" more "), "{first}");
    let shown: Vec<&str> = first
        .lines()
        .filter_map(|line| line.split("  ").nth(1))
        .filter(|title| title.starts_with("ticket "))
        .collect();
    assert_eq!(shown.len(), 40);
    assert_eq!(shown.last(), Some(&"ticket 00"));
}

#[test]
fn ls_refuses_a_step_kind_and_quotes_a_path_with_a_space() {
    let bench = Bench::new();
    bench.refused(&["ls", "--kind", "deliver"], "cotx find");
    for number in 0..13 {
        let title = format!("note {number}");
        bench.succeeds(&[
            "log",
            "--as",
            "WEB",
            "--in",
            "my shop/page",
            "--kind",
            "fact",
            "--title",
            &title,
        ]);
    }
    let first = bench.succeeds_lines(&["ls", "my shop/page"]);
    let next = "more: cotx ls \"my shop/page\" --page 2";
    assert!(first.ends_with(next), "{first}");
}

#[test]
fn find_refuses_more_words_than_it_can_weigh() {
    let bench = Bench::new();
    bench.refused(&["find", &"zq ".repeat(1100)], "at most 200 words");
}

#[test]
fn find_lists_newest_first_without_words_when_a_filter_is_given() {
    let bench = Bench::new();
    let d1 = note(&bench, "decision", "a/one", "first decision", "body d1");
    let f1 = note(&bench, "fact", "a/two", "first fact", "body f1");
    let d2 = note(&bench, "decision", "b", "second decision", "body d2");
    let f2 = note(&bench, "fact", "a/two", "second fact", "body f2");
    let f3 = id_of(&bench.succeeds(&[
        "log", "--as", "API", "--in", "a/two", "--kind", "fact", "--title", "api fact", "--body",
        "body api",
    ]));
    for args in [
        &["find", "--kind", "decision"][..],
        &["find", "", "--kind", "decision"],
        &["find", "   ", "--kind", "decision"],
    ] {
        let out = bench.succeeds_lines(args);
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines[0], "2 found", "{args:?}: {out}");
        assert!(lines[1].starts_with(&format!("{d2}  ")), "{out}");
        assert_eq!(lines[2], "body d2", "{out}");
        assert!(lines[3].starts_with(&format!("{d1}  ")), "{out}");
        assert_eq!(lines[4], "body d1", "{out}");
    }
    let under_a = bench.succeeds_lines(&["find", "--in", "a"]);
    let ids: Vec<&str> = under_a
        .lines()
        .skip(1)
        .filter(|line| line.contains("  ["))
        .map(|line| line.split(' ').next().unwrap())
        .collect();
    assert_eq!(ids, [f3.as_str(), f2.as_str(), f1.as_str(), d1.as_str()]);
    assert!(under_a.contains("body api") && under_a.contains("body f2"));
    assert!(!under_a.contains("body f1") && !under_a.contains("body d1"));
    let by_room = bench.succeeds_lines(&["find", "--room", "API"]);
    assert!(by_room.starts_with("1 found") && by_room.contains("api fact"));
    let combined = bench.succeeds_lines(&["find", "--in", "a", "--kind", "fact", "--room", "WEB"]);
    assert!(
        combined.starts_with("2 found")
            && combined.contains("second fact")
            && combined.contains("first fact")
            && !combined.contains("api fact"),
        "{combined}"
    );
    let ticket = bench.issued();
    bench.succeeds(&["accept", &ticket, "--as", "WEB"]);
    bench.succeeds(&["deliver", &ticket, "--as", "WEB", "--saw", "checked live"]);
    let steps = bench.succeeds_lines(&["find", "--kind", "deliver"]);
    assert!(
        steps.starts_with("1 found") && steps.contains("checked live"),
        "{steps}"
    );
    for number in 0..6 {
        note(
            &bench,
            "incident",
            "ops",
            &format!("incident {number}"),
            &format!("detail {number}"),
        );
    }
    let page1 = bench.succeeds_lines(&["find", "--kind", "incident"]);
    assert!(page1.starts_with("6 found"), "{page1}");
    assert!(page1.contains("detail 5") && page1.contains("detail 4"));
    assert!(!page1.contains("detail 3"));
    assert!(page1.ends_with("\n1 more: add --page 2"), "{page1}");
    let page2 = bench.succeeds_lines(&["find", "--kind", "incident", "--page", "2"]);
    assert!(page2.contains("incident 0") && !page2.contains("detail 0"));
    let old_id = id_of(&set(&bench, "rule:old-filter", "old title", "old body"));
    bench.succeeds(&[
        "set",
        "rule:old-filter",
        "--as",
        "ORC",
        "--in",
        "home/rule",
        "--title",
        "new title",
        "--body",
        "new body",
    ]);
    let replaced = bench.succeeds_lines(&["find", "--in", "home/rule", "--old"]);
    assert!(
        replaced.contains("new title") && replaced.contains(&format!("{old_id}  ")),
        "{replaced}"
    );
    let none = bench.succeeds_lines(&["find", "--kind", "cancel", "--room", "API"]);
    assert_eq!(
        none,
        "nothing matches; try no --kind, no --room, or cotx ls"
    );
    for bad in [
        &["find"][..],
        &["find", ""],
        &["find", "   "],
        &["find", "--old"],
        &["find", "--page", "1"],
        &["find", "--in", ""],
        &["find", "--in", "/"],
        &["find", "--in", "   "],
    ] {
        bench.refused(bad, "no words to find");
    }
}

#[test]
fn typed_words_found_later_say_that_newer_messages_exist() {
    let bench = Bench::new();
    let mut ledger = cotx::open(&bench.db).unwrap();
    let mut say = |words: &str| {
        let page = Page {
            room: "WEB",
            path: "projects/web",
            title: words,
            body: words,
        };
        cotx::log(&mut ledger, cotx::Note::Said, &page).unwrap()
    };
    let first = say("return the costume by six").to_string();
    say("returns are fine until eight now");
    say("what time is the return");
    let note = "raw words; 1 later message may change them: cotx find --kind said";
    for args in [["find", "costume"], ["get", &first]] {
        let out = bench.succeeds_lines(&args);
        assert!(out.contains(note), "{out}");
    }
    let newest = bench.succeeds_lines(&["find", "what time is"]);
    assert!(!newest.contains("raw words"), "{newest}");
}
