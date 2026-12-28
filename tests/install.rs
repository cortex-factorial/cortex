mod common;

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

use common::{BINARY, files, text};
use rusqlite::Connection;

struct Home {
    top: PathBuf,
    home: PathBuf,
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.top);
    }
}

fn copy(from: &Path, to: &Path) {
    if from.is_dir() {
        fs::create_dir_all(to).unwrap();
        for path in files(from) {
            copy(&path, &to.join(path.file_name().unwrap()));
        }
    } else {
        fs::copy(from, to).unwrap();
    }
}

fn snapshot(folder: &Path, found: &mut BTreeMap<PathBuf, Vec<u8>>) {
    for path in files(folder) {
        if path.is_dir() {
            found.insert(path.clone(), Vec::new());
            snapshot(&path, found);
        } else {
            found.insert(path.clone(), fs::read(&path).unwrap());
        }
    }
}

impl Home {
    fn new() -> Home {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let top = std::env::temp_dir().join(format!("cotx-init-{}-{number}", std::process::id()));
        let _ = fs::remove_dir_all(&top);
        let home = top.join("บ้าน ของ ฉัน");
        fs::create_dir_all(home.join(".cotx")).unwrap();
        let source = Path::new(env!("CARGO_MANIFEST_DIR"));
        for part in ["praxis", "skills"] {
            copy(&source.join(part), &home.join(".cotx").join(part));
        }
        fs::copy(BINARY, home.join(".cotx").join(Home::program())).unwrap();
        Home { top, home }
    }

    fn program() -> &'static std::ffi::OsStr {
        Path::new(BINARY).file_name().unwrap()
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(self.home.join(".cotx").join(Home::program()));
        command
            .args(args)
            .env_remove("COTX_DB")
            .env_remove("CLAUDE_PROJECT_DIR")
            .env_remove("CLAUDE_CODE_SESSION_ID");
        command
    }

    fn run(&self, args: &[&str]) -> Output {
        self.command(args).output().unwrap()
    }

    fn ok(&self, args: &[&str]) -> String {
        let output = self.run(args);
        assert!(
            output.status.success(),
            "{args:?}: {}",
            text(&output.stderr)
        );
        text(&output.stdout)
    }

    fn start(&self, folder: &str) -> (String, String) {
        let cwd = self
            .home
            .join(folder)
            .display()
            .to_string()
            .replace('\\', "/");
        let mut child = self
            .command(&["hook", "start"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let input = format!("{{\"cwd\":\"{cwd}\",\"session_id\":\"s-1\"}}");
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
        let output = child.wait_with_output().unwrap();
        assert_eq!(output.status.code(), Some(0));
        (text(&output.stdout), text(&output.stderr))
    }

    fn sql(&self) -> Connection {
        Connection::open(self.home.join(".cotx/ledger.db")).unwrap()
    }

    fn keys(&self) -> Vec<String> {
        let ledger = self.sql();
        let mut rows = ledger
            .prepare("SELECT key FROM log WHERE key IS NOT NULL ORDER BY key")
            .unwrap();
        rows.query_map([], |row| row.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    }

    fn all(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        let mut found = BTreeMap::new();
        snapshot(&self.home, &mut found);
        found
    }

    fn read(&self, path: &str) -> String {
        fs::read_to_string(self.home.join(path)).unwrap()
    }
}

#[test]
fn without_names_it_lists_the_sets_then_the_departments_and_writes_nothing() {
    let home = Home::new();
    let before = home.all();
    let out = home.ok(&["init"]);
    let lines: Vec<&str> = out.lines().collect();
    let names: Vec<&str> = lines
        .iter()
        .map(|line| line.split(':').next().unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "praxis",
            "accounting-office",
            "fde",
            "software-house",
            "web-studio",
            "department",
            "accounting",
            "bridge",
            "project",
            "service",
            "setup",
            "software",
            "web",
            "choose"
        ],
        "{out}"
    );
    assert!(
        lines[3].ends_with("(software, project, service, bridge)"),
        "{out}"
    );
    assert!(
        lines[11].contains("a web app") && lines[11].ends_with("(4 rooms)"),
        "{out}"
    );
    assert_eq!(lines[13], "choose: cotx init <name> [<name> ...]");
    assert_eq!(home.all(), before);
}

#[test]
fn an_unknown_name_is_refused_before_anything_is_written() {
    let home = Home::new();
    fs::write(
        home.home.join(".cotx/praxis/broken.json"),
        r#"{"suits":"x","departments":["web","gone"]}"#,
    )
    .unwrap();
    fs::write(
        home.home.join(".cotx/praxis/web.json"),
        r#"{"suits":"x","departments":["web"]}"#,
    )
    .unwrap();
    let before = home.all();
    for (args, expected) in [
        (
            ["init", "software", "nope"],
            "no praxis or department nope; cotx init lists them",
        ),
        (
            ["init", "core", "software"],
            "no praxis or department core; cotx init lists them",
        ),
        (
            ["init", "software", "broken"],
            "praxis broken: no department gone",
        ),
        (
            ["init", "software", "web"],
            "web is a praxis and a department; rename one",
        ),
    ] {
        let output = home.run(&args);
        assert_eq!(output.status.code(), Some(1));
        assert_eq!(
            text(&output.stderr).trim_end(),
            format!("refused: {expected}")
        );
    }
    assert_eq!(home.all(), before);
}

fn rooms(home: &Home) -> Vec<String> {
    home.keys()
        .iter()
        .filter_map(|key| key.strip_prefix("room:"))
        .map(String::from)
        .collect()
}

#[test]
fn each_shipped_set_brings_its_rooms_into_an_empty_home() {
    for (set, expected) in [
        ("accounting-office", "ACK ACL BRG MAG ORC PRJ SVC"),
        ("software-house", "BRG DVO MAG ORC PRJ SVC SWD SWL SWT"),
        ("web-studio", "BRG MAG ORC PRJ SVC WEL WEM"),
    ] {
        let home = Home::new();
        home.ok(&["init", set]);
        assert_eq!(rooms(&home).join(" "), expected, "{set}");
    }
}

#[test]
fn two_sets_together_load_each_shared_department_once() {
    let home = Home::new();
    let out = home.ok(&["init", "accounting-office", "web-studio", "project"]);
    let loaded: Vec<&str> = out
        .lines()
        .filter(|line| line.contains(": added "))
        .map(|line| line.split(':').next().unwrap())
        .collect();
    assert_eq!(
        loaded,
        [
            "accounting",
            "bridge",
            "core",
            "myelin",
            "orc",
            "project",
            "service",
            "web"
        ]
    );
    assert_eq!(
        rooms(&home).join(" "),
        "ACK ACL BRG MAG ORC PRJ SVC WEL WEM"
    );
}

#[test]
fn a_set_the_owner_writes_installs() {
    let home = Home::new();
    fs::write(
        home.home.join(".cotx/praxis/mine.json"),
        r#"{"suits":"my own","departments":["web","project"]}"#,
    )
    .unwrap();
    assert!(
        home.ok(&["init"])
            .contains("\nmine: my own (web, project)\n")
    );
    home.ok(&["init", "mine"]);
    assert_eq!(rooms(&home).join(" "), "MAG ORC PRJ WEL WEM");
}

#[test]
fn no_shipped_set_has_the_name_of_a_department() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"));
    let praxis = source.join("praxis");
    let departments = praxis.join("departments");
    assert!(departments.join("core").is_dir());
    for path in files(&praxis)
        .into_iter()
        .filter(|path| path.parent() == Some(praxis.as_path()))
    {
        let name = path.file_stem().unwrap();
        assert!(!departments.join(name).exists(), "{name:?}");
    }
}

#[test]
fn fde_brings_only_the_assistant_and_orc_with_the_guide_for_a_client() {
    let home = Home::new();
    home.ok(&["init", "fde"]);
    let keys = home.keys();
    let rooms: Vec<&String> = keys.iter().filter(|key| key.starts_with("room:")).collect();
    assert_eq!(rooms, ["room:MAG", "room:ORC"]);
    let card = home.ok(&["me", "--as", "MAG"]);
    for line in ["flow:MAG/order", "flow:MAG/harness", "rule:MAG/setup-first"] {
        assert!(card.contains(line), "{line}: {card}");
    }
    for file in ["SKILL", "build", "tools", "measure", "install"] {
        assert!(
            home.home
                .join(format!(".claude/skills/fde-harness/{file}.md"))
                .is_file(),
            "{file}"
        );
    }
}

#[test]
fn software_alone_brings_core_orc_rooms_settings_and_skills() {
    let home = Home::new();
    let out = home.ok(&["init", "software"]);
    let rooms: Vec<String> = home
        .keys()
        .into_iter()
        .filter(|key| key.starts_with("room:"))
        .collect();
    assert_eq!(
        rooms,
        [
            "room:DVO", "room:MAG", "room:ORC", "room:SWD", "room:SWL", "room:SWT"
        ]
    );
    let rows = home.sql();
    let strangers: i64 = rows
        .query_row(
            "SELECT count(*) FROM log WHERE room <> 'cotx' OR kind <> 'set'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(strangers, 0);
    for folder in [
        "projects/myelin",
        "projects/orc",
        "projects/software",
        "projects/software/developer",
        "projects/software/tester",
        "projects/deploy",
    ] {
        let settings = home.read(&format!("{folder}/.claude/settings.json"));
        let (program, say): (String, String) = rows
            .query_row(
                "SELECT json_extract(?1, '$.hooks.SessionStart[0].hooks[0].command'),
                   json_extract(?1, '$.hooks.UserPromptSubmit[0].hooks[0].args')",
                [&settings],
                |row| row.try_into(),
            )
            .unwrap();
        assert!(
            Path::new(&program).is_absolute() && Path::new(&program).is_file(),
            "{program}"
        );
        assert_eq!(say, "[\"hook\",\"say\"]");
        assert!(
            !home
                .home
                .join(folder)
                .join(".claude/settings.local.json")
                .exists()
        );
        assert!(
            out.contains(&home.home.join(folder).display().to_string()),
            "{out}"
        );
    }
    assert_eq!(
        home.read("CLAUDE.md"),
        home.read(".cotx/praxis/departments/CLAUDE.template.md")
    );
    assert!(
        home.home
            .join(".claude/skills/software-build/SKILL.md")
            .is_file()
    );
    assert_eq!(
        home.read(".claude/skills/orc-order/SKILL.md"),
        home.read(".cotx/skills/orc-order/SKILL.md")
    );
    for skill in ["devops-place-key", "read-document"] {
        let file = format!(".claude/skills/{skill}/SKILL.md");
        assert!(home.home.join(file).is_file(), "{skill}");
    }
    assert!(
        out.contains("software: added") && out.contains("open a chat in:"),
        "{out}"
    );
    let me = home.ok(&["me", "--as", "SWL"]);
    for part in [
        "SWL: Software lead",
        "parent: ORC",
        "does not: Repairs",
        "\nrule:index  Open only",
        "\nrule:SWL/ticket  ",
        "\nrule:SWL/permission  may: ",
        "\nrule:SWL/tools  ",
        "\nflow:SWL/build  an app",
    ] {
        assert!(me.contains(part), "{part}: {me}");
    }
    let flow = home.ok(&["get", "flow:SWL/build"]);
    assert!(
        flow.contains("check | who: lead | skill: software-review | passes: "),
        "{flow}"
    );
    assert!(flow.contains("| fails: make"), "{flow}");
    let permission = home.ok(&["get", "rule:SWL/permission"]);
    assert!(
        permission.contains("sites staging: look, click, type\n"),
        "{permission}"
    );
    assert!(
        permission.contains("ask: push a branch, push or deploy to production, production write"),
        "{permission}"
    );
    let ticket = home.ok(&["get", "rule:SWL/ticket"]);
    assert!(ticket.contains("\nfor: issuer"), "{ticket}");
    let tester = home.ok(&["get", "room:SWT"]);
    assert!(
        tester.contains("\nneeds: a staging address and test account, named on the ticket or in the project's facts\n"),
        "{tester}"
    );
}

#[test]
fn a_later_run_adds_what_is_missing_and_changes_nothing_there() {
    let home = Home::new();
    home.ok(&["init", "software"]);
    home.ok(&[
        "set",
        "rule:tickets",
        "--as",
        "ORC",
        "--in",
        "home/rule",
        "--title",
        "my own rule",
    ]);
    let software = home.keys();
    home.ok(&["init", "web"]);
    let both = home.keys();
    assert!(both.len() > software.len() && software.iter().all(|key| both.contains(key)));
    assert!(both.contains(&"room:WEM".to_string()));
    let before = home.all();
    let out = home.ok(&["init", "software", "web"]);
    for line in out.lines().take(4) {
        assert!(line.ends_with(": added 0 rows and 0 skills"), "{out}");
    }
    assert!(!out.contains("settings.json is there"), "{out}");
    assert_eq!(home.all(), before);
    assert!(home.ok(&["get", "rule:tickets"]).contains("my own rule"));
}

#[test]
fn init_denies_reading_secret_files_and_keeps_what_the_owner_removed() {
    let home = Home::new();
    home.ok(&["init", "software"]);
    let path = "projects/software/developer/.claude/settings.json";
    let denies = |text: &str, rule: &str| -> bool {
        home.sql()
            .query_row(
                "SELECT ?2 IN (SELECT value FROM json_each(?1, '$.permissions.deny'))",
                [text, rule],
                |row| row.get(0),
            )
            .unwrap()
    };
    let written = home.read(path);
    for rule in [
        "Read(//**/.env)",
        "Read(.env.*)",
        "Read(!.env.example)",
        "Read(//**/*.pem)",
        "Read(//**/id_ed25519)",
        "Read(//**/credentials.json)",
        "Read(//**/.git-credentials)",
        "Read(~/.ssh/**)",
    ] {
        assert!(denies(&written, rule), "{rule}: {written}");
    }
    let edited: String = home
        .sql()
        .query_row(
            "SELECT json_remove(?1, '$.permissions.deny[0]')",
            [&written],
            |row| row.get(0),
        )
        .unwrap();
    assert!(!denies(&edited, "Read(.env.*)"));
    fs::write(home.home.join(path), &edited).unwrap();
    home.ok(&["init", "software"]);
    assert_eq!(home.read(path), edited);
}

#[test]
fn files_that_are_there_stay_byte_for_byte() {
    let home = Home::new();
    let kept = [
        ("CLAUDE.md", "mine\r\n"),
        (
            "projects/software/.claude/settings.json",
            "{\"model\":\"x\"}",
        ),
        ("projects/orc/.claude/settings.json", "not json"),
    ];
    for (path, content) in kept {
        let path = home.home.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }
    let out = home.ok(&["init", "software"]);
    for (path, content) in kept {
        assert_eq!(home.read(path), content);
    }
    assert!(out.contains("CLAUDE.md is there"), "{out}");
    let told: Vec<&str> = out
        .lines()
        .filter(|line| line.ends_with("is there; add the two hooks by hand, see README"))
        .collect();
    assert_eq!(told.len(), 2, "{out}");
    assert!(
        told.iter().any(|line| line.contains("software"))
            && told.iter().any(|line| line.contains("orc")),
        "{out}"
    );
}

#[test]
fn hook_start_in_a_fresh_home_prints_the_card_and_backs_up_once_a_day() {
    let home = Home::new();
    home.ok(&["init", "software"]);
    let backup = home.home.join(".cotx/backup");
    let (card, err) = home.start("projects/software/tester");
    assert!(
        card.starts_with("SWT: Tester") && err.is_empty(),
        "{card}{err}"
    );
    let made = files(&backup);
    assert_eq!(made.len(), 1);
    let first = fs::read(&made[0]).unwrap();
    home.ok(&[
        "log", "--as", "SWT", "--in", "a", "--kind", "fact", "--title", "t",
    ]);
    home.start("projects/software");
    assert_eq!(files(&backup), made);
    assert_eq!(fs::read(&made[0]).unwrap(), first);
    let mut command = home.command(&["get", "room:SWT"]);
    command.env("COTX_DB", &made[0]);
    assert!(command.output().unwrap().status.success());
    let foreign = [
        "notes.txt",
        "ledger-2000-01-01.db.bak",
        "ledger-latest.db",
        "ledger-2000-1-1.db",
        "old-ledger-2000-01-01.db",
    ];
    for name in foreign {
        fs::write(backup.join(name), "mine").unwrap();
    }
    for day in 1..=20 {
        fs::write(backup.join(format!("ledger-2000-01-{day:02}.db")), "old").unwrap();
    }
    home.start("projects/software");
    for name in foreign {
        assert_eq!(
            fs::read_to_string(backup.join(name)).unwrap(),
            "mine",
            "{name}"
        );
    }
    assert_eq!(files(&backup).len(), 14 + foreign.len());
    assert!(made[0].exists());
    assert!(!backup.join("ledger-2000-01-07.db").exists());
    assert!(backup.join("ledger-2000-01-08.db").exists());
}

#[test]
fn a_backup_that_fails_says_so_and_the_start_goes_on() {
    let home = Home::new();
    home.ok(&["init", "software"]);
    fs::write(home.home.join(".cotx/backup"), "in the way").unwrap();
    let (card, err) = home.start("projects/software");
    assert!(card.starts_with("SWL: "), "{card}");
    assert_eq!(err.lines().count(), 1, "{err}");
    assert!(err.contains("no backup made"), "{err}");
}

#[test]
fn every_department_loads_and_nothing_is_lost_to_masking() {
    let home = Home::new();
    let names: Vec<String> = files(&home.home.join(".cotx/praxis/departments"))
        .into_iter()
        .filter(|path| path.join("agent.json").is_file())
        .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    let mut args = vec!["init"];
    args.extend(names.iter().map(String::as_str));
    home.ok(&args);
    let (masked, long, empty): (i64, i64, i64) = home
        .sql()
        .query_row(
            "SELECT sum(instr(title || body, '[masked') > 0), sum(length(title) > 200),
               sum(trim(title) = '' OR trim(body) = '' AND key LIKE 'flow:%') FROM log",
            [],
            |row| row.try_into(),
        )
        .unwrap();
    assert_eq!((masked, long, empty), (0, 0, 0));
    for room in [
        "ORC", "MAG", "ACK", "ACL", "BRG", "PRJ", "SVC", "DVO", "WEL", "WEM", "SWL", "SWD", "SWT",
    ] {
        assert!(home.ok(&["me", "--as", room]).starts_with(room));
    }
}

#[test]
fn help_starts_with_the_version_and_lists_init() {
    let home = Home::new();
    let help = home.ok(&["help"]);
    assert_eq!(
        help.lines().next().unwrap(),
        format!("cotx {}", env!("CARGO_PKG_VERSION"))
    );
    assert!(help.contains("cotx init [<name> ...]"));
    assert!(help.chars().count() <= 1200);
}

#[test]
fn only_the_assistant_hears_of_a_question_to_the_owner_in_another_chat() {
    let home = Home::new();
    home.ok(&["init", "software"]);
    let said = home.ok(&[
        "issue",
        "--as",
        "SWL",
        "--to",
        "DVO",
        "--in",
        "projects/software",
        "--title",
        "Release",
        "--uat",
        "live",
    ]);
    let id = said.split(' ').next().unwrap();
    let line = format!("{id}  the owner is asked in the chat of DVO: Release to production?");
    let card = |room| home.ok(&["me", "--as", room]);
    home.ok(&["accept", id, "--as", "DVO"]);
    assert!(card("MAG").contains("no ticket waits for you"));
    let ask = ["wait", id, "--as", "DVO", "--saw", "Release to production?"];
    home.ok(&ask);
    assert!(card("MAG").contains(&line));
    assert!(!card("SWL").contains(&line));
    home.ok(&["deliver", id, "--as", "DVO", "--saw", "done"]);
    assert!(!card("MAG").contains(&line));
}

#[test]
fn a_card_shows_the_rules_of_its_room_in_full_and_fits_the_start_hook() {
    let home = Home::new();
    home.ok(&[
        "init",
        "software",
        "service",
        "bridge",
        "web",
        "accounting",
        "project",
    ]);
    let keys = home.keys();
    for room in keys.iter().filter_map(|key| key.strip_prefix("room:")) {
        let card = home.ok(&["me", "--as", room]);
        let size = card.chars().count() + 5 * 130;
        assert!(size < 9_900, "{room}: {size}");
        let mine = format!("rule:{room}/");
        for key in keys.iter().filter(|key| key.starts_with(&mine)) {
            let line = card
                .lines()
                .find(|line| line.starts_with(&format!("{key}  ")));
            assert!(!line.unwrap().ends_with('…'), "{key}");
        }
    }
    let books = home.ok(&["me", "--as", "ACL"]);
    assert!(books.contains("projects/accounting/vault/entries.csv"));
}
