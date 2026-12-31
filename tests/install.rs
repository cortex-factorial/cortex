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
        let temp = std::env::temp_dir();
        let temp = if cfg!(windows) {
            temp
        } else {
            temp.canonicalize().unwrap()
        };
        let top = temp.join(format!("cotx-init-{}-{number}", std::process::id()));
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
                .join(format!(".cotx/skills/fde-harness/{file}.md"))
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
    assert!(!home.home.join(".claude").exists());
    for skill in ["software-build", "devops-place-key", "read-document"] {
        let page = home.ok(&["get", &format!("skill:SWD/{skill}")]);
        let file = format!(".cotx/skills/{skill}/SKILL.md");
        let whole = fs::read_to_string(home.home.join(&file)).unwrap();
        assert!(page.contains(whole.trim_end()), "{page}");
        let beside = home.home.join(".cotx").join("skills").join(skill);
        let beside = beside.display().to_string().replace('\\', "/");
        let line = format!("\nfolder of its files: {beside}\n");
        assert!(page.contains(&line), "{line}: {page}");
        assert!(!page.contains("open: "), "{page}");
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
        "\nrule:index  One call reads a step: cotx get <ticket> flow:<ROOM>/<name> skill:<ROOM>/<name>",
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
        assert!(line.contains(": added 0 rows, "), "{out}");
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
        .filter(|line| line.ends_with("is there; left as it is: cotx hooks"))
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
    let set = home.top.join("more/one/SKILL.md");
    write(&set, "---\ndescription: One\n---\n");
    let set = home.top.join("more").display().to_string();
    home.ok(&["skills", &set, "--name", "more"]);
    let keys = home.keys();
    for room in keys.iter().filter_map(|key| key.strip_prefix("room:")) {
        let card = home.ok(&["me", "--as", room]);
        let folder = card.lines().find(|line| line.starts_with("your folder: "));
        let folder = folder.map_or(0, |line| line.chars().count());
        let size = card.chars().count() - folder + 100 + 5 * 130;
        assert!(size < 9_900, "{room}: {size}");
        let mine = format!("rule:{room}/");
        for key in keys.iter().filter(|key| key.starts_with(&mine)) {
            let line = card
                .lines()
                .find(|line| line.starts_with(&format!("{key}  ")));
            let page = home.ok(&["get", key]);
            let for_lead = card.contains("\nkind: child room")
                && page.lines().any(|line| line == "for: orchestrator");
            assert!(for_lead || !line.unwrap().ends_with('…'), "{key}");
        }
    }
    let books = home.ok(&["me", "--as", "ACL"]);
    assert!(books.contains("projects/accounting/vault/entries.csv"));
}

#[test]
fn no_shipped_text_sends_a_room_to_a_skill_file_or_to_a_card_it_has() {
    let home = Home::new();
    home.ok(&["init", "software", "web", "accounting", "service", "bridge"]);
    let guide = home.read("CLAUDE.md");
    assert!(guide.contains("do not run `cotx me` again"), "{guide}");
    assert!(guide.contains("cotx get skill:<ROOM>/<name>"), "{guide}");
    assert!(guide.contains("needs no manual"), "{guide}");
    let one = "cotx get <ticket> flow:<ROOM>/<name> skill:<ROOM>/<name> rule:check rule:tickets";
    assert!(guide.contains(one), "{guide}");
    let old: i64 = home
        .sql()
        .query_row(
            "SELECT count(*) FROM log WHERE title || body LIKE '%.cotx/skills/%'
               AND key NOT LIKE 'skill:%'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(old, 0);
    assert!(!guide.contains(".cotx/skills") && !guide.contains(".cotx\\skills"));
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

#[test]
fn the_card_shows_the_steps_of_a_flow_and_the_skills_of_the_room() {
    let home = Home::new();
    home.ok(&["init", "software"]);
    let card = home.ok(&["me", "--as", "SWD"]);
    assert!(
        card.contains("> make SWD (software-build) > verify SWD (eng-verify) >"),
        "{card}"
    );
    assert!(card.contains("\nskill:SWD/eng-verify  Use when"), "{card}");
    let how = "\nskills: cotx get skill:SWD/<name>\nskill:SWD/";
    assert!(card.contains(how), "{card}");
    let folder = home
        .home
        .join("projects")
        .join("software")
        .join("developer");
    let folder = folder.display().to_string().replace('\\', "/");
    let line = format!("\nyour folder: {folder}\n");
    assert!(card.contains(&line), "{line}: {card}");
    assert!(
        !card.contains("orc-order") && !card.contains("skill:SWD/devops"),
        "{card}"
    );
    for room in ["SWL", "SWD", "SWT", "DVO", "MAG", "ORC"] {
        assert!(home.ok(&["me", "--as", room]).chars().count() < 9_900);
    }
}

#[test]
fn a_set_of_skills_becomes_one_line_on_the_card_and_is_found_by_word() {
    let home = Home::new();
    home.ok(&["init", "software"]);
    let set = home.top.join("Some Skills");
    let page = |name: &str, about: &str| {
        write(
            &set.join("skills").join(name).join("SKILL.md"),
            &format!("---\nname: x\ndescription: {about}\n---\nbody of {name}\n"),
        );
    };
    page("kotlin-testing", "\"Tests: with Kotest\"");
    page("kotlin-ktor", ">-\n  Servers\n  with Ktor");
    page("seo", "Search pages");
    page("bare/inner", "One inside a category");
    write(&set.join("skills/seo/extra/more.md"), "more");
    write(&set.join("hooks/hooks.json"), "{\"hooks\":{}}");
    let folder = set.display().to_string();
    let out = home.ok(&["skills", &folder, "--name", "some"]);
    assert!(
        out.starts_with("some: 4 new, 0 changed, 4 in the index"),
        "{out}"
    );
    assert!(out.contains("hooks not taken over: "), "{out}");
    assert!(!home.home.join(".cotx/skills/some/hooks").exists());
    assert_eq!(home.read(".cotx/skills/some/seo/extra/more.md"), "more");
    let card = home.ok(&["me", "--as", "SWD"]);
    let lines = card.lines().filter(|line| line.contains("some"));
    assert_eq!(
        lines.filter(|line| line.starts_with("skill:some")).count(),
        1
    );
    assert!(!card.contains("kotlin"), "{card}");
    let found = home.ok(&["find", "kotest", "--in", "home/skill/some"]);
    assert!(
        found.contains("Tests: with Kotest")
            && found.contains("open: .cotx/skills/some/kotlin-testing/SKILL.md"),
        "{found}"
    );
    assert!(
        home.ok(&["get", "skill:some/kotlin-ktor"])
            .contains("Servers with Ktor")
    );
    let groups = home.ok(&["ls", "home/skill/some"]);
    assert!(
        groups.contains("kotlin/  2") && groups.contains("bare/  1"),
        "{groups}"
    );
    let again = home.ok(&["skills", &folder, "--name", "some"]);
    assert!(again.starts_with("some: 0 new, 0 changed, 4 in"), "{again}");
    page("seo", "Search pages, newer");
    let newer = home.ok(&["skills", &folder, "--name", "some"]);
    assert!(newer.starts_with("some: 0 new, 1 changed, 4 in"), "{newer}");
}

#[test]
fn skills_are_taken_from_a_claude_folder_a_plugin_market_or_one_skill() {
    let home = Home::new();
    home.ok(&["init", "web"]);
    let skill = "---\ndescription: About it\n---\n";
    for (number, place) in [
        ".claude/skills/one/SKILL.md",
        "plugins/tool/skills/one/SKILL.md",
        "one/SKILL.md",
        "SKILL.md",
    ]
    .iter()
    .enumerate()
    {
        let folder = home.top.join(format!("source{number}"));
        write(&folder.join(place), skill);
        let name = format!("set{number}");
        let out = home.ok(&["skills", &folder.display().to_string(), "--name", &name]);
        assert!(out.contains(": 1 new, 0 changed, 1 in"), "{place}: {out}");
    }
    let empty = home.top.join("empty");
    fs::create_dir_all(&empty).unwrap();
    for args in [
        vec!["skills".to_string(), empty.display().to_string()],
        vec![
            "skills".into(),
            home.top.join("source0").display().to_string(),
            "--name".into(),
            "MAG".into(),
        ],
        vec![
            "skills".into(),
            home.top.join("source0").display().to_string(),
            "--name".into(),
            "web-check".into(),
        ],
        vec![
            "skills".into(),
            home.home.join(".cotx").display().to_string(),
            "--name".into(),
            "own".into(),
        ],
    ] {
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        assert!(!home.run(&args).status.success(), "{args:?}");
    }
}

#[test]
fn hooks_written_over_are_named_on_the_card_and_put_back_beside_the_others() {
    let home = Home::new();
    home.ok(&["init", "software"]);
    assert_eq!(home.ok(&["hooks"]).trim(), "every room has its two hooks");
    assert!(!home.ok(&["me", "--as", "MAG"]).contains("not in place in"));
    let place = "projects/software/.claude/settings.json";
    let other = r#"{"model":"x","hooks":{"SessionStart":[{"hooks":[{"type":"command","command":"other"}]}]}}"#;
    fs::write(home.home.join(place), other).unwrap();
    fs::remove_file(home.home.join("projects/deploy/.claude/settings.json")).unwrap();
    fs::write(
        home.home.join("projects/orc/.claude/settings.json"),
        "not json",
    )
    .unwrap();
    let card = home.ok(&["me", "--as", "MAG"]);
    assert!(
        card.contains(
            "not in place in projects/deploy, projects/orc, projects/software: rule:MAG/hooks"
        ),
        "{card}"
    );
    assert!(!home.ok(&["me", "--as", "SWL"]).contains("not in place"));
    let named = home.ok(&["hooks"]);
    assert!(
        named.contains("projects/software: missing SessionStart and UserPromptSubmit"),
        "{named}"
    );
    assert_eq!(home.read(place), other);
    assert!(home.ok(&["hooks", "--leave"]).contains("quiet"));
    assert!(!home.ok(&["me", "--as", "MAG"]).contains("not in place in"));
    assert!(home.ok(&["hooks"]).contains("do not ask again"));
    fs::remove_file(
        home.home
            .join("projects/software/tester/.claude/settings.json"),
    )
    .unwrap();
    assert!(
        home.ok(&["me", "--as", "MAG"])
            .contains("not in place in projects/software/tester: rule:MAG/hooks")
    );
    let back = home.ok(&["hooks", "--restore"]);
    assert!(
        back.contains("projects/orc: settings.json is not valid JSON"),
        "{back}"
    );
    assert!(back.contains("secret-file deny lines added"), "{back}");
    assert_eq!(home.read("projects/orc/.claude/settings.json"), "not json");
    assert_eq!(
        home.read("projects/software/.claude/settings.before-cotx.json"),
        other
    );
    let text = home.read(place);
    for part in [
        "\"other\"",
        "\"model\": \"x\"",
        "\"say\"",
        "\"start\"",
        ".cotx/skills/**",
    ] {
        assert!(text.contains(part), "{part}: {text}");
    }
    assert!(
        home.home
            .join("projects/deploy/.claude/settings.json")
            .is_file()
    );
    let left = home.ok(&["hooks"]);
    assert!(
        left.starts_with("projects/orc: ") && left.lines().count() == 3,
        "{left}"
    );
}

impl Home {
    fn change(&self, key: &str, room: &str, place: &str, body: &str) -> Output {
        self.run(&[
            "set", key, "--as", room, "--in", place, "--title", "t", "--body", body,
        ])
    }

    fn may(&self, key: &str, room: &str, place: &str, body: &str) {
        let output = self.change(key, room, place, body);
        assert!(
            output.status.success(),
            "{key} as {room}: {}",
            text(&output.stderr)
        );
    }

    fn may_not(&self, key: &str, room: &str, place: &str, body: &str, expected: &str) {
        let before = self.all();
        let output = self.change(key, room, place, body);
        assert_eq!(output.status.code(), Some(1), "{key} as {room}");
        assert_eq!(text(&output.stderr).trim_end(), expected, "{key} as {room}");
        assert_eq!(self.all(), before, "{key} as {room}");
    }
}

const DEVELOPER: &str = "projects/software/developer";
const CHILD: &str = "kind: child room\nparent: SWL";

fn installed() -> Home {
    let home = Home::new();
    home.ok(&[
        "init",
        "software-house",
        "web-studio",
        "accounting-office",
        "fde",
    ]);
    home
}

#[test]
fn a_room_cannot_change_what_is_another_rooms() {
    let home = installed();
    for (key, room, who) in [
        ("rule:SWD/permission", "SWT", "ORC"),
        ("rule:SWD/permission", "SWD", "ORC"),
        ("rule:SWD/permission", "SWL", "ORC"),
        ("rule:ORC/permission", "ORC", "MAG"),
        ("rule:answer-style", "MAG", "ORC"),
        ("rule:tickets", "SWL", "ORC"),
        ("flow:anything", "SWL", "ORC"),
        ("skill:anything", "SWD", "ORC"),
        ("rule:NOPE/x", "SWD", "ORC"),
        ("flow:SWL/build", "SWD", "SWL or ORC"),
        ("flow:SWD/build", "SWL", "SWD or ORC"),
        ("skill:SWD/software-build", "SWL", "SWD or ORC"),
        ("rule:SWD/developer-diff", "SWL", "SWD or ORC"),
        ("rule:SWD/release", "SWT", "SWD, ORC or SWL"),
        ("rule:SWD/release", "WEL", "SWD, ORC or SWL"),
        ("rule:ACL/twice", "SWL", "ACL, ORC or ACK"),
    ] {
        let expected = format!("refused: only {who} may set {key}, not {room}");
        home.may_not(key, room, "home/rule", "b", &expected);
    }
    home.may_not(
        "room:SWD",
        "SWT",
        "projects/software/tester",
        CHILD,
        "refused: only SWD or ORC may set room:SWD, not SWT",
    );
    home.may_not(
        "room:SWD",
        "SWL",
        DEVELOPER,
        CHILD,
        "refused: only SWD or ORC may set room:SWD, not SWL",
    );
    home.may_not(
        "room:SWD",
        "SWD",
        "projects/software/tester",
        CHILD,
        "refused: only ORC may change the folder of room:SWD, not SWD",
    );
    for body in [
        "kind: orchestrator\nparent: SWL",
        "kind: child room\nparent: ORC",
        "parent: SWL",
    ] {
        home.may_not(
            "room:SWD",
            "SWD",
            DEVELOPER,
            body,
            "refused: only ORC may change the kind or parent of room:SWD, not SWD",
        );
    }
    home.may_not(
        "room:ORC",
        "ORC",
        "projects/myelin",
        "kind: orchestrator",
        "refused: only MAG may change the folder of room:ORC, not ORC",
    );
    home.may_not(
        "room:ORC",
        "MAG",
        "projects/orc",
        "kind: child room",
        "refused: no room may change the kind or parent of room:ORC",
    );
    for key in ["rule:tickets", "room:cotx"] {
        home.may_not(
            key,
            "cotx",
            "home/rule",
            "b",
            "refused: no room cotx; name a room that exists",
        );
    }
}

#[test]
fn rooms_leads_and_setup_keep_their_own_work() {
    let home = installed();
    for (key, room) in [
        ("rule:SWD/developer-diff", "SWD"),
        ("rule:SWD/greeting", "SWD"),
        ("flow:SWD/build", "SWD"),
        ("flow:SWL/build", "SWL"),
        ("rule:MAG/greeting", "MAG"),
        ("rule:SWD/release", "SWL"),
        ("rule:SWT/release", "SWL"),
        ("rule:SWD/release", "SWL"),
        ("rule:ACL/twice", "ACK"),
        ("rule:WEM/ticket", "WEL"),
        ("rule:SWD/permission", "ORC"),
        ("rule:answer-style", "ORC"),
        ("flow:SWD/build", "ORC"),
        ("rule:ORC/permission", "MAG"),
    ] {
        home.may(key, room, "home/rule", "b");
    }
    let own = "kind: child room\nparent: SWL\ndoes: writes the code";
    home.may("room:SWD", "SWD", DEVELOPER, own);
    home.may("room:SWT", "ORC", "projects/software/qa", CHILD);
    home.may("room:ORC", "MAG", "projects/shared", "kind: orchestrator");
    home.may("room:NEW", "ORC", "projects/new", "kind: child room");
    let out = home.ok(&["init", "software-house"]);
    assert!(out.contains("software: added 0 rows"), "{out}");
    home.ok(&["hooks"]);
    let set = home.top.join("more/one/SKILL.md");
    write(&set, "---\ndescription: One\n---\n");
    home.ok(&["skills", &home.top.join("more").display().to_string()]);
}

#[test]
fn a_retired_key_stays_retired_through_init_and_a_rerun_of_skills() {
    let home = installed();
    let set = home.top.join("more");
    write(
        &set.join("kotlin/SKILL.md"),
        "---\ndescription: Kotest\n---\n",
    );
    write(&set.join("seo/SKILL.md"), "---\ndescription: Pages\n---\n");
    let folder = set.display().to_string();
    home.ok(&["skills", &folder]);
    for key in [
        "rule:SWD/developer-diff",
        "flow:SWD/build",
        "skill:SWD/eng-verify",
        "skill:more/kotlin",
    ] {
        home.ok(&["retire", key, "--as", "ORC", "--why", "unused"]);
    }
    let out = home.ok(&["init", "software-house"]);
    assert!(out.contains("software: added 0 rows"), "{out}");
    let again = home.ok(&["skills", &folder]);
    assert!(
        again.starts_with("more: 0 new, 0 changed, 1 in the index"),
        "{again}"
    );
    let card = home.ok(&["me", "--as", "SWD"]);
    for gone in [
        "rule:SWD/developer-diff",
        "flow:SWD/build",
        "skill:SWD/eng-verify",
    ] {
        assert!(!card.contains(&format!("\n{gone}  ")), "{gone}: {card}");
        assert!(home.ok(&["get", gone]).contains("\nretired; "), "{gone}");
    }
    assert!(
        home.ok(&["get", "skill:more/kotlin"])
            .contains("\nretired; ")
    );
}

#[test]
fn restore_adds_the_secret_file_lines_behind_the_owners_own() {
    let home = Home::new();
    home.ok(&["init", "software"]);
    let place = "projects/software/.claude/settings.json";
    let mine = r#"{"permissions":{"deny":["Read(mine.secret)","Read(.env.*)","Bash(rm:*)"]},"hooks":{"SessionStart":[{"hooks":[{"type":"command","command":"other"}]}]},"model":"x"}"#;
    fs::write(home.home.join(place), mine).unwrap();
    let said = home.ok(&["hooks", "--restore"]);
    let text = home.read(place);
    let sql = home.sql();
    let (first, total, different, hooks, order): (String, i64, i64, i64, String) = sql
        .query_row(
            "SELECT
              (SELECT group_concat(value, ',') FROM json_each(?1, '$.permissions.deny') WHERE key < 3),
              (SELECT count(*) FROM json_each(?1, '$.permissions.deny')),
              (SELECT count(DISTINCT value) FROM json_each(?1, '$.permissions.deny')),
              json_array_length(?1, '$.hooks.SessionStart'),
              (SELECT group_concat(key, ',') FROM json_each(?1))",
            [&text],
            |row| row.try_into(),
        )
        .unwrap();
    assert_eq!(first, "Read(mine.secret),Read(.env.*),Bash(rm:*)", "{text}");
    let shipped: i64 = sql
        .query_row(
            "SELECT json_array_length(?1)",
            [home.read(".cotx/praxis/departments/core/deny.json")],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(
        (total, different, hooks),
        (shipped + 2, shipped + 2, 2),
        "{text}"
    );
    assert_eq!(order, "permissions,hooks,model", "{text}");
    assert!(
        said.contains(&format!("; {} secret-file deny lines added", shipped - 1)),
        "{said}"
    );
    assert_eq!(
        home.read("projects/software/.claude/settings.before-cotx.json"),
        mine
    );
    home.ok(&["hooks", "--restore"]);
    home.ok(&["init", "software"]);
    assert_eq!(home.read(place), text);
}

#[test]
fn settings_that_cannot_be_merged_are_named_and_left_as_they_are() {
    let home = Home::new();
    home.ok(&["init", "software"]);
    let place = "projects/software/.claude/settings.json";
    for broken in [
        "{\"model\":",
        "[1]",
        "{\"permissions\":\"all\"}",
        "{\"permissions\":{\"deny\":\"Read(x)\"}}",
        "{\"permissions\":{\"allow\":{}}}",
        "{\"hooks\":[]}",
        "{\"hooks\":{\"SessionStart\":{}}}",
    ] {
        fs::write(home.home.join(place), broken).unwrap();
        let said = home.ok(&["hooks", "--restore"]);
        assert!(
            said.contains("projects/software: settings.json ") && said.contains("; not touched"),
            "{broken}: {said}"
        );
        assert_eq!(home.read(place), broken);
    }
}

#[test]
fn a_skill_page_shows_the_notes_of_the_ledger_and_stays_in_its_folder() {
    let home = Home::new();
    home.ok(&["init", "software"]);
    let key = "skill:ORC/orc-checks";
    let set = |body: &str| {
        let line = [
            "set",
            key,
            "--as",
            "ORC",
            "--in",
            "home/skill",
            "--title",
            "checks",
            "--body",
            body,
        ];
        let said = home.ok(&line);
        said.split(' ').next().unwrap().to_string()
    };
    let noted = set("open: .cotx/skills/orc-checks/SKILL.md\nLOCAL-NOTE: never on Fridays");
    let page = home.ok(&["get", key]);
    assert!(
        page.contains("\nLOCAL-NOTE: never on Fridays\nfolder of its files: "),
        "{page}"
    );
    let outside = home.home.join("SKILL.md");
    fs::write(&outside, "outside text").unwrap();
    for path in [
        outside.display().to_string().replace('\\', "/"),
        "../../SKILL.md".into(),
    ] {
        set(&format!("open: .cotx/skills/{path}"));
        let page = home.ok(&["get", key]);
        assert!(!page.contains("outside text"), "{page}");
    }
    let older = home.ok(&["get", &noted]);
    assert!(
        older.contains("LOCAL-NOTE") && !older.contains("folder of its files"),
        "{older}"
    );
}

#[test]
fn service_rules_stay_department_agnostic_and_core_rules_avoid_noise() {
    let home = Home::new();
    home.ok(&["init", "accounting-office"]);
    let swl_refs: i64 = home
        .sql()
        .query_row(
            "SELECT count(*) FROM log WHERE title || body LIKE '%SWL%'
               OR title || body LIKE '%cotx ls software%'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(swl_refs, 0);
    let lookup = home.ok(&["get", "rule:lookup"]);
    assert!(
        lookup.contains("do not scan unrelated rooms or flows")
            && lookup.contains("cotx find (--kind, --room, --in)")
            && lookup.contains("batch cotx get"),
        "{lookup}"
    );
    let record = home.ok(&["get", "rule:record"]);
    assert!(record.contains("casual remarks"), "{record}");
    let ledger_first = home.ok(&["get", "rule:ORC/ledger-first"]);
    assert!(
        ledger_first.contains("read the card given at chat start")
            && !ledger_first.contains(": cotx me --as ORC first"),
        "{ledger_first}"
    );
}
