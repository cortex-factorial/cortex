mod common;

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime};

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

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

const DEVELOPER: &str = "projects/software/developer";
const OWN: &str = "projects/software/.claude/settings.json";

impl Home {
    fn made_by_the_old_program() -> Home {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let old = std::env::var_os("COTX_OLD").expect("COTX_OLD names a cotx built at 202bdf8");
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let top =
            std::env::temp_dir().join(format!("cotx-upgrade-{}-{number}", std::process::id()));
        let _ = fs::remove_dir_all(&top);
        let home = Home {
            home: top.join("my home"),
            top,
        };
        home.files_of(Path::new(&old));
        home.ok(&["init", "software-house"]);
        home.ok(&[
            "set",
            "rule:MAG/greeting",
            "--as",
            "MAG",
            "--in",
            "home/rule",
            "--title",
            "Greeting",
            "--body",
            "say moo",
        ]);
        home.ok(&[
            "issue",
            "--as",
            "MAG",
            "--to",
            "ORC",
            "--in",
            "tools/a",
            "--title",
            "Old order",
            "--uat",
            "seen",
            "--body",
            "-",
        ]);
        let set = home.top.join("more");
        write(&set.join("one/SKILL.md"), "---\ndescription: One\n---\n");
        home.ok(&["skills", &set.display().to_string()]);
        home.hook("start", DEVELOPER, "");
        home.hook("say", DEVELOPER, "zebrafish before the upgrade");
        write(
            &home.home.join(OWN),
            r#"{"model":"x","permissions":{"deny":["Read(mine.secret)"]},"hooks":{"Stop":[{"hooks":[{"type":"command","command":"mine"}]}]}}"#,
        );
        home
    }

    fn program(&self) -> PathBuf {
        let name = Path::new(BINARY).file_name().unwrap();
        self.home.join(".cotx").join(name)
    }

    fn files_of(&self, program: &Path) {
        fs::create_dir_all(self.home.join(".cotx")).unwrap();
        let source = Path::new(env!("CARGO_MANIFEST_DIR"));
        for part in ["praxis", "skills"] {
            copy(&source.join(part), &self.home.join(".cotx").join(part));
        }
        fs::copy(program, self.program()).unwrap();
    }

    fn upgrade(&self) -> String {
        self.files_of(Path::new(BINARY));
        self.ok(&["init", "software-house"])
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(self.program());
        command
            .args(args)
            .env_remove("COTX_DB")
            .env_remove("CLAUDE_PROJECT_DIR")
            .env_remove("CLAUDE_CODE_SESSION_ID");
        command
    }

    fn ok(&self, args: &[&str]) -> String {
        let output = self.command(args).output().unwrap();
        assert!(
            output.status.success(),
            "{args:?}: {}",
            text(&output.stderr)
        );
        text(&output.stdout)
    }

    fn hook(&self, event: &str, folder: &str, prompt: &str) -> String {
        let cwd = self.home.join(folder).display().to_string();
        let cwd = cwd.replace('\\', "/");
        let input = format!("{{\"cwd\":\"{cwd}\",\"session_id\":\"s-1\",\"prompt\":\"{prompt}\"}}");
        let mut child = self
            .command(&["hook", event])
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
        let output = child.wait_with_output().unwrap();
        assert!(output.stderr.is_empty(), "{}", text(&output.stderr));
        text(&output.stdout)
    }

    fn rows(&self) -> Vec<String> {
        let ledger = Connection::open(self.home.join(".cotx/ledger.db")).unwrap();
        let mut rows = ledger
            .prepare(
                "SELECT concat_ws('|', id, at, room, kind, path, title, body, to_room, of, key, uat)
                 FROM log ORDER BY id",
            )
            .unwrap();
        rows.query_map([], |row| row.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    }

    fn settings(&self) -> BTreeMap<PathBuf, String> {
        let mut found = BTreeMap::new();
        let mut folders = vec![self.home.join("projects")];
        while let Some(folder) = folders.pop() {
            for path in files(&folder) {
                if path.is_dir() {
                    folders.push(path);
                } else if path.ends_with(".claude/settings.json") {
                    found.insert(path.clone(), fs::read_to_string(&path).unwrap());
                }
            }
        }
        found
    }

    fn kept(&self, rows: &[String], settings: &BTreeMap<PathBuf, String>) {
        assert_eq!(&self.rows()[..rows.len()], rows);
        assert_eq!(&self.settings(), settings);
    }
}

#[test]
#[ignore]
fn upgrade_keeps_rows_settings_and_hooks_and_can_retire_an_old_key() {
    let home = Home::made_by_the_old_program();
    let (rows, settings) = (home.rows(), home.settings());
    let card = home.ok(&["me", "--as", "MAG"]);
    let out = home.upgrade();
    assert!(!out.contains(": added 1"), "{out}");
    home.kept(&rows, &settings);
    assert_eq!(home.rows().len(), rows.len());
    let now = home.ok(&["me", "--as", "MAG"]);
    for line in card.lines() {
        assert!(now.contains(line.trim()), "{line}: {now}");
    }
    assert!(home.hook("start", DEVELOPER, "").starts_with("SWD: "));
    home.hook("say", DEVELOPER, "zebrafish after");
    assert!(home.ok(&["find", "zebrafish"]).starts_with("2 found"));
    home.ok(&["retire", "rule:MAG/greeting", "--as", "MAG", "--why", "old"]);
    assert!(!home.ok(&["me", "--as", "MAG"]).contains("say moo"));
    home.ok(&["retire", "skill:more/one", "--as", "ORC", "--why", "old"]);
    home.upgrade();
    assert!(!home.ok(&["me", "--as", "MAG"]).contains("say moo"));
    home.kept(&rows, &settings);
}

#[test]
#[ignore]
fn upgrade_leaves_an_owners_settings_until_restore_adds_to_them() {
    let home = Home::made_by_the_old_program();
    let (rows, settings) = (home.rows(), home.settings());
    home.upgrade();
    home.kept(&rows, &settings);
    let said = home.ok(&["hooks", "--restore"]);
    assert!(said.contains("secret-file deny lines added"), "{said}");
    let after = fs::read_to_string(home.home.join(OWN)).unwrap();
    for part in [
        "\"model\": \"x\"",
        "Read(mine.secret)",
        "\"mine\"",
        "\"say\"",
        "\"start\"",
        "Read(//**/.env)",
    ] {
        assert!(after.contains(part), "{part}: {after}");
    }
    assert_eq!(
        fs::read_to_string(
            home.home
                .join("projects/software/.claude/settings.before-cotx.json")
        )
        .unwrap(),
        settings[&home.home.join(OWN)]
    );
    for (path, was) in &settings {
        if !path.ends_with(OWN) {
            assert_eq!(&fs::read_to_string(path).unwrap(), was, "{path:?}");
        }
    }
    assert_eq!(home.ok(&["hooks"]).trim(), "every room has its two hooks");
}

#[test]
#[ignore]
fn upgrade_takes_a_body_from_a_file_into_an_old_ledger() {
    let home = Home::made_by_the_old_program();
    let (rows, settings) = (home.rows(), home.settings());
    home.upgrade();
    let note = home.top.join("note.txt");
    write(&note, "first line\nsecond line\n");
    let note = note.display().to_string();
    let log = [
        "log",
        "--as",
        "MAG",
        "--in",
        "tools/a",
        "--kind",
        "fact",
        "--title",
        "t",
        "--body-file",
    ];
    let said = home.ok(&[&log[..], &[&note]].concat());
    let id = said.split(' ').next().unwrap();
    assert!(home.ok(&["get", id]).contains("first line\nsecond line"));
    let secret = home.home.join(".env");
    write(&secret, "plain words");
    let secret = secret.display().to_string();
    let output = home
        .command(&[&log[..], &[&secret]].concat())
        .output()
        .unwrap();
    assert!(text(&output.stderr).contains("deny list covers"));
    assert_eq!(home.rows().len(), rows.len() + 1);
    home.kept(&rows, &settings);
}

#[test]
#[ignore]
fn upgrade_clears_an_old_draft_and_still_stores_waiting_words() {
    let home = Home::made_by_the_old_program();
    let (rows, settings) = (home.rows(), home.settings());
    home.upgrade();
    let waiting = home.home.join(".cotx/waiting");
    let room = home.home.join(DEVELOPER).display().to_string();
    write(
        &waiting.join("2026-1"),
        &format!("{room}\n2026-01-01T00:00:00Z\nkept words"),
    );
    write(&waiting.join("old.tmp"), "half");
    fs::File::options()
        .write(true)
        .open(waiting.join("old.tmp"))
        .unwrap()
        .set_modified(SystemTime::now() - Duration::from_secs(7_200))
        .unwrap();
    assert!(home.hook("start", DEVELOPER, "").starts_with("SWD: "));
    assert!(files(&waiting).is_empty());
    assert_eq!(home.rows().len(), rows.len() + 1);
    assert!(home.rows().last().unwrap().contains("kept words"));
    home.kept(&rows, &settings);
}
