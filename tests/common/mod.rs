#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

use cotx::{Entry, Kind, State};
use rusqlite::Connection;

pub const BINARY: &str = env!("CARGO_BIN_EXE_cotx");

pub struct Bench {
    pub folder: PathBuf,
    pub db: PathBuf,
}

impl Drop for Bench {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.folder);
    }
}

impl Bench {
    pub fn new() -> Bench {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let folder = std::env::temp_dir().join(format!(
            "cotx-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        let db = folder.join("test.db");
        cotx::create(&db).unwrap();
        let ledger = cotx::open(&db).unwrap();
        for room in ["ORC", "WEB", "API", "ห้องเว็บ"] {
            let key = format!("room:{room}");
            let entry = Entry {
                room: "ORC",
                kind: Kind::Setting { key: &key },
                path: "home/room",
                title: room,
                body: if room == "ORC" {
                    "kind: orchestrator"
                } else {
                    ""
                },
            };
            cotx::put(&ledger, &entry).unwrap();
        }
        Bench { folder, db }
    }

    pub fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(BINARY);
        command
            .args(args)
            .env("COTX_DB", &self.db)
            .env_remove("CLAUDE_PROJECT_DIR")
            .env_remove("CLAUDE_CODE_SESSION_ID");
        command
    }

    pub fn run(&self, args: &[&str]) -> Output {
        self.command(args).output().unwrap()
    }

    pub fn succeeds(&self, args: &[&str]) -> String {
        let output = self.run(args);
        assert!(
            output.status.success(),
            "{args:?}: {}",
            text(&output.stderr)
        );
        assert!(output.stderr.is_empty());
        let line = text(&output.stdout);
        assert_eq!(line.lines().count(), 1, "{line}");
        line.trim_end().to_string()
    }

    pub fn succeeds_lines(&self, args: &[&str]) -> String {
        let output = self.run(args);
        assert!(
            output.status.success(),
            "{args:?}: {}",
            text(&output.stderr)
        );
        assert!(output.stderr.is_empty());
        text(&output.stdout).trim_end().to_string()
    }

    pub fn refused(&self, args: &[&str], expected: &str) {
        let before = self.rows();
        let output = self.run(args);
        let line = text(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "{args:?}: {line}");
        assert!(output.stdout.is_empty());
        assert_eq!(line.lines().count(), 1, "{line}");
        assert!(line.contains(expected), "{args:?}: {line}");
        assert_eq!(self.rows(), before, "{args:?} wrote a row");
    }

    pub fn sql(&self) -> Connection {
        Connection::open(&self.db).unwrap()
    }

    pub fn rows(&self) -> i64 {
        self.sql()
            .query_row("SELECT count(*) FROM log", [], |row| row.get(0))
            .unwrap()
    }

    pub fn issued(&self) -> String {
        let line = self.succeeds(&ISSUE);
        line.split(' ').next().unwrap().to_string()
    }

    pub fn state(&self, id: &str) -> State {
        let ledger = cotx::open(&self.db).unwrap();
        cotx::ticket(&ledger, id.parse().unwrap()).unwrap().state
    }
}

pub const ISSUE: [&str; 11] = [
    "issue",
    "--as",
    "ORC",
    "--to",
    "WEB",
    "--in",
    "site/home",
    "--title",
    "Fix the menu",
    "--uat",
    "menu opens",
];

pub fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

pub fn issue_with(option: &str, value: &'static str) -> Vec<&'static str> {
    let mut args = ISSUE.to_vec();
    let at = args.iter().position(|word| *word == option).unwrap();
    args[at + 1] = value;
    args
}

pub fn files(folder: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = fs::read_dir(folder)
        .unwrap()
        .map(|item| item.unwrap().path())
        .collect();
    found.sort();
    found
}

pub fn set(bench: &Bench, key: &str, title: &str, body: &str) -> String {
    bench.succeeds(&[
        "set",
        key,
        "--as",
        "ORC",
        "--in",
        "home/rule",
        "--title",
        title,
        "--body",
        body,
    ])
}

pub fn id_of(line: &str) -> String {
    line.split(' ').next().unwrap().to_string()
}

pub fn note(bench: &Bench, kind: &str, path: &str, title: &str, body: &str) -> String {
    id_of(&bench.succeeds(&[
        "log", "--as", "WEB", "--in", path, "--kind", kind, "--title", title, "--body", body,
    ]))
}
