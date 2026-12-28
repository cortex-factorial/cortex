mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

use common::*;
use cotx::{Entry, Kind, Move};
use rusqlite::Connection;

#[test]
fn database_refuses_update_delete_and_replace() {
    let bench = Bench::new();
    let sql = bench.sql();
    let snapshot = || -> String {
        sql.query_row(
            "SELECT group_concat(id || room || kind || title) FROM log",
            [],
            |row| row.get(0),
        )
        .unwrap()
    };
    let before = snapshot();
    for attack in [
        "UPDATE log SET title = 'x'",
        "DELETE FROM log",
        "DELETE FROM log WHERE id = 1",
        "INSERT OR REPLACE INTO log (id, at, room, kind, path, title, body) VALUES (1, '', 'x', 'set', '', '', '')",
    ] {
        let error = sql.execute(attack, []).unwrap_err().to_string();
        assert!(error.contains("append only"), "{attack}: {error}");
    }
    assert_eq!(snapshot(), before);
}

#[test]
fn ledger_sits_beside_the_program_when_env_is_unset_or_empty() {
    let bench = Bench::new();
    let program = bench.folder.join(Path::new(BINARY).file_name().unwrap());
    fs::copy(BINARY, &program).unwrap();
    for value in [None, Some("")] {
        let mut command = Command::new(&program);
        command.args(["accept", "1", "--as", "WEB"]);
        match value {
            None => command.env_remove("COTX_DB"),
            Some(value) => command.env("COTX_DB", value),
        };
        let output = command.output().unwrap();
        let line = text(&output.stderr);
        assert!(line.contains("no ledger at"), "{line}");
        assert!(line.contains("ledger.db"), "{line}");
        assert!(!bench.folder.join("ledger.db").exists());
    }
    cotx::create(&bench.folder.join("ledger.db")).unwrap();
    let output = Command::new(&program)
        .args(["accept", "1", "--as", "WEB"])
        .env_remove("COTX_DB")
        .output()
        .unwrap();
    assert!(text(&output.stderr).contains("no ticket 1"));
}

const HOLD: &str = "COTX_HOLD_DB";

#[test]
#[ignore]
fn helper_that_inserts_and_never_commits() {
    let Some(db) = std::env::var_os(HOLD) else {
        return;
    };
    let db = PathBuf::from(db);
    let ledger = cotx::open(&db).unwrap();
    ledger
        .execute_batch("PRAGMA cache_size = 1; BEGIN IMMEDIATE")
        .unwrap();
    let filler = "x".repeat(1_000_000);
    let entry = Entry {
        room: "WEB",
        kind: Kind::Step {
            step: Move::Accept,
            ticket: 5,
        },
        path: "site/home",
        title: "",
        body: &filler,
    };
    cotx::put(&ledger, &entry).unwrap();
    fs::write(db.with_extension("ready"), "").unwrap();
    thread::sleep(Duration::from_secs(60));
}

#[test]
fn a_process_killed_before_commit_leaves_no_row() {
    let bench = Bench::new();
    assert_eq!(bench.issued(), "5");
    let rows = bench.rows();
    let size = fs::metadata(&bench.db).unwrap().len();
    let mut helper = Command::new(std::env::current_exe().unwrap())
        .args([
            "helper_that_inserts_and_never_commits",
            "--exact",
            "--ignored",
        ])
        .env(HOLD, &bench.db)
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let ready = bench.db.with_extension("ready");
    for _ in 0..600 {
        if ready.exists() {
            break;
        }
        thread::sleep(Duration::from_millis(50));
    }
    let inserted = ready.exists();
    let spilled = fs::metadata(&bench.db).unwrap().len() > size;
    helper.kill().unwrap();
    helper.wait().unwrap();
    assert!(inserted && spilled);
    assert!(bench.folder.join("test.db-journal").exists());
    assert_eq!(
        bench.succeeds(&["accept", "5", "--as", "WEB"]),
        "5 accepted by WEB"
    );
    assert_eq!(bench.rows(), rows + 1);
}

fn fails_plainly(bench: &Bench, db: &Path, expected: &str) {
    let output = bench.command(&ISSUE).env("COTX_DB", db).output().unwrap();
    let line = text(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{line}");
    assert!(output.stdout.is_empty());
    assert_eq!(line.lines().count(), 1, "{line}");
    assert!(line.contains(expected), "{line}");
    assert!(line.len() < 300 && !line.contains("CREATE"), "{line}");
    assert!(!line.contains("panicked"), "{line}");
}

fn left_alone(bench: &Bench, content: &[u8], expected: &str) {
    fs::write(&bench.db, content).unwrap();
    let before = files(&bench.folder);
    fails_plainly(bench, &bench.db, expected);
    assert_eq!(fs::read(&bench.db).unwrap(), content, "{expected}");
    assert_eq!(files(&bench.folder), before, "{expected}");
}

#[test]
fn a_file_that_is_not_our_ledger_is_left_alone() {
    let bench = Bench::new();
    let healthy = fs::read(&bench.db).unwrap();
    let mut headless = healthy.clone();
    headless[..16].fill(0);
    left_alone(&bench, b"", "not a Cortex ledger");
    left_alone(&bench, b"x", "not a Cortex ledger");
    left_alone(&bench, &b"my notes\n".repeat(200), "not a Cortex ledger");
    left_alone(&bench, &headless, "not a Cortex ledger");
    let mut garbled = healthy.clone();
    garbled[100..].fill(0xAB);
    left_alone(&bench, &garbled, "ledger database failed");
    left_alone(
        &bench,
        &healthy[..healthy.len() / 2],
        "ledger database failed",
    );
}

#[test]
fn another_programs_database_is_left_alone() {
    let bench = Bench::new();
    let other = bench.folder.join("other.db");
    let owner = Connection::open(&other).unwrap();
    owner.execute_batch("CREATE TABLE log (a)").unwrap();
    left_alone(&bench, &fs::read(&other).unwrap(), "not a Cortex ledger");
    owner
        .execute_batch("PRAGMA journal_mode = WAL; INSERT INTO log VALUES (1)")
        .unwrap();
    fs::copy(
        other.with_extension("db-wal"),
        bench.db.with_extension("db-wal"),
    )
    .unwrap();
    left_alone(&bench, &fs::read(&other).unwrap(), "not a Cortex ledger");
}

#[test]
fn the_mark_and_the_version_are_checked() {
    let bench = Bench::new();
    let mark = |pragma: &str| -> u32 {
        bench
            .sql()
            .query_row(&format!("PRAGMA {pragma}"), [], |row| row.get(0))
            .unwrap()
    };
    assert_eq!(
        (mark("application_id"), mark("user_version")),
        (0x434F_5458, 1)
    );
    let healthy = fs::read(&bench.db).unwrap();
    for (change, expected) in [
        ("PRAGMA user_version = 2", "made by a newer cotx"),
        ("PRAGMA user_version = 0", "not a Cortex ledger"),
        ("PRAGMA application_id = 7", "not a Cortex ledger"),
    ] {
        fs::write(&bench.db, &healthy).unwrap();
        bench.sql().execute_batch(change).unwrap();
        left_alone(&bench, &fs::read(&bench.db).unwrap(), expected);
    }
}

#[test]
fn a_missing_ledger_is_not_made() {
    let bench = Bench::new();
    for db in [
        bench.folder.join("new.db"),
        bench.folder.join("absent").join("new.db"),
    ] {
        let before = files(&bench.folder);
        fails_plainly(&bench, &db, "no ledger at");
        assert_eq!(files(&bench.folder), before);
    }
}

#[test]
fn create_succeeds_once_when_many_try_at_once() {
    let bench = Bench::new();
    for round in 0..10 {
        let folder = bench.folder.join(format!("round-{round}"));
        fs::create_dir(&folder).unwrap();
        let db = folder.join("ledger.db");
        let barrier = std::sync::Barrier::new(8);
        let results: Vec<cotx::Result<()>> = thread::scope(|scope| {
            let racers: Vec<_> = (0..8)
                .map(|_| {
                    scope.spawn(|| {
                        barrier.wait();
                        cotx::create(&db)
                    })
                })
                .collect();
            racers
                .into_iter()
                .map(|racer| racer.join().unwrap())
                .collect()
        });
        assert_eq!(results.iter().filter(|result| result.is_ok()).count(), 1);
        for error in results.into_iter().filter_map(Result::err) {
            assert!(error.to_string().contains("already exists"), "{error}");
        }
        assert_eq!(files(&folder), std::slice::from_ref(&db));
        cotx::open(&db).unwrap();
    }
}

#[test]
fn create_leaves_what_is_there() {
    let bench = Bench::new();
    let content = fs::read(&bench.db).unwrap();
    assert!(cotx::create(&bench.db).is_err());
    assert_eq!(fs::read(&bench.db).unwrap(), content);
    let lost = bench.folder.join("lost.db");
    fs::write(bench.folder.join("lost.db-journal"), "old").unwrap();
    let error = cotx::create(&lost).unwrap_err().to_string();
    assert!(error.contains("lost ledger"), "{error}");
    assert!(!lost.exists());
}

#[test]
fn open_does_not_wait_for_the_write_lock() {
    let bench = Bench::new();
    for hold in ["BEGIN IMMEDIATE", "BEGIN EXCLUSIVE"] {
        let holder = bench.sql();
        holder.execute_batch(hold).unwrap();
        let started = std::time::Instant::now();
        cotx::open(&bench.db).unwrap();
        assert!(started.elapsed() < Duration::from_secs(2), "{hold}");
    }
}

#[test]
fn table_requires_uat_on_issue_and_only_there() {
    let bench = Bench::new();
    for attack in [
        "INSERT INTO log (at, room, kind, path, title, body, to_room) VALUES ('', 'a', 'issue', '', '', '', 'b')",
        "INSERT INTO log (at, room, kind, path, title, body, uat) VALUES ('', 'a', 'set', '', '', '', 'u')",
    ] {
        let error = bench.sql().execute(attack, []).unwrap_err().to_string();
        assert!(error.contains("CHECK"), "{attack}: {error}");
    }
}

#[test]
fn a_read_only_ledger_is_left_alone() {
    let bench = Bench::new();
    let content = fs::read(&bench.db).unwrap();
    let writable = fs::metadata(&bench.db).unwrap().permissions();
    let mut locked = writable.clone();
    locked.set_readonly(true);
    fs::set_permissions(&bench.db, locked).unwrap();
    fails_plainly(&bench, &bench.db, "readonly");
    assert!(fs::metadata(&bench.db).unwrap().permissions().readonly());
    fs::set_permissions(&bench.db, writable).unwrap();
    assert_eq!(fs::read(&bench.db).unwrap(), content);
}

#[cfg(windows)]
#[test]
fn a_ledger_that_cannot_be_read_is_left_alone() {
    use std::os::windows::fs::OpenOptionsExt;

    let bench = Bench::new();
    let content = fs::read(&bench.db).unwrap();
    let holder = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(&bench.db)
        .unwrap();
    fails_plainly(&bench, &bench.db, "cannot read");
    drop(holder);
    assert_eq!(fs::read(&bench.db).unwrap(), content);
}

#[test]
fn a_ledger_locked_past_the_busy_timeout_is_left_alone() {
    let bench = Bench::new();
    let content = fs::read(&bench.db).unwrap();
    for hold in [
        "BEGIN EXCLUSIVE",
        "BEGIN IMMEDIATE",
        "BEGIN; SELECT count(*) FROM log",
    ] {
        let holder = bench.sql();
        holder.execute_batch(hold).unwrap();
        let started = std::time::Instant::now();
        fails_plainly(&bench, &bench.db, "database is locked");
        assert!(started.elapsed() >= Duration::from_secs(9), "{hold}");
        drop(holder);
        assert_eq!(fs::read(&bench.db).unwrap(), content, "{hold}");
    }
}
