use std::fs::{self, File};
use std::io::{Error as Io, ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use rusqlite::{Connection, OpenFlags};

use crate::{Error, Result, refuse, sql};

const BUSY_TIMEOUT: Duration = Duration::from_secs(10);
const KEPT_BACKUPS: usize = 14;

pub fn open(file: &Path) -> Result<Connection> {
    check_mark(file)?;
    let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let ledger = Connection::open_with_flags(file, flags)?;
    ledger.busy_timeout(BUSY_TIMEOUT)?;
    Ok(ledger)
}

fn check_mark(file: &Path) -> Result<()> {
    let name = file.display();
    let mut header = Vec::with_capacity(100);
    match File::open(file).and_then(|found| found.take(100).read_to_end(&mut header)) {
        Ok(_) => {}
        Err(cause) if cause.kind() == ErrorKind::NotFound => {
            return refuse(format!("no ledger at {name}; point COTX_DB at your ledger"));
        }
        Err(cause) => return refuse(format!("cannot read {name}: {cause}")),
    }
    let number = |at: usize| {
        let bytes = header.get(at..at + 4)?.try_into().ok()?;
        Some(u32::from_be_bytes(bytes))
    };
    let ours = header.starts_with(b"SQLite format 3\0") && number(68) == Some(sql::APPLICATION_ID);
    match number(60) {
        Some(sql::VERSION) if ours => Ok(()),
        Some(newer) if ours && newer > sql::VERSION => {
            refuse(format!("{name} was made by a newer cotx; use that one"))
        }
        _ => refuse(format!(
            "{name} is not a Cortex ledger; point COTX_DB at your ledger"
        )),
    }
}

fn beside(file: &Path, suffix: &str) -> PathBuf {
    let mut name = file.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

pub fn create(file: &Path) -> Result<()> {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let name = file.display();
    if !file.exists() && beside(file, "-journal").exists() {
        return refuse(format!(
            "{name}-journal is left from a lost ledger; move it away first"
        ));
    }
    let number = NEXT.fetch_add(1, Ordering::Relaxed);
    let draft = beside(file, &format!(".new-{}-{number}", std::process::id()));
    let made = build(&draft).and_then(|()| match fs::hard_link(&draft, file) {
        Ok(()) => Ok(()),
        Err(cause) if cause.kind() == ErrorKind::AlreadyExists => refuse(format!(
            "{name} already exists; create makes only a new ledger"
        )),
        Err(cause) => refuse(format!("cannot create {name}: {cause}")),
    });
    let _ = fs::remove_file(&draft);
    made
}

fn build(file: &Path) -> Result<()> {
    let ledger = Connection::open(file)?;
    ledger.execute_batch(&format!("BEGIN; {} {} COMMIT;", sql::SCHEMA, sql::mark()))?;
    ledger.close().map_err(|(_, cause)| Error::Database(cause))
}

pub(crate) fn backup(ledger: &Connection, file: &Path) -> Result<()> {
    let lost = |cause: Io| Error::Refused(format!("no backup made: {cause}"));
    let folder = file.with_file_name("backup");
    let today: String = ledger.query_row(sql::TODAY, [], |row| row.get(0))?;
    if !folder.join(&today).exists() {
        fs::create_dir_all(&folder).map_err(lost)?;
        let part = folder.join(format!("{}.part", std::process::id()));
        ledger.execute(sql::BACKUP, [part.to_string_lossy()])?;
        fs::rename(part, folder.join(today)).map_err(lost)?;
    }
    let mut old = Vec::new();
    for item in fs::read_dir(&folder).map_err(lost)? {
        let name = item
            .map_err(lost)?
            .file_name()
            .to_string_lossy()
            .into_owned();
        if ledger.query_row(sql::IS_BACKUP, [&name], |row| row.get(0))? {
            old.push(name);
        }
    }
    old.sort();
    for name in old.iter().rev().skip(KEPT_BACKUPS) {
        fs::remove_file(folder.join(name)).map_err(lost)?;
    }
    Ok(())
}
