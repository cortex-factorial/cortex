use std::fs::{self, File};
use std::io::{ErrorKind, Read, stdin};
use std::path::Path;

use regex::Regex;
use rusqlite::Connection;

use crate::{Error, Result, refuse, sql};

const BODY_BYTES: usize = 1_000_000;
const SHIPPED: &str = include_str!("../praxis/departments/core/deny.json");

pub fn body(ledger: &Path, inline: Option<&str>, file: Option<&str>) -> Result<Option<String>> {
    match (inline, file) {
        (Some(_), Some(_)) => refuse("give --body or --body-file, not both"),
        (Some("-"), None) => text(stdin().lock(), "standard input").map(Some),
        (_, None) => Ok(None),
        (None, Some(path)) => from_file(ledger, path).map(Some),
    }
}

fn from_file(ledger: &Path, name: &str) -> Result<String> {
    let unread = |cause: std::io::Error| Error::Refused(format!("cannot read {name}: {cause}"));
    let denied = || {
        refuse(format!(
            "{name} is a file the secret-file deny list covers; not read"
        ))
    };
    let lists = lists(ledger)?;
    let named = std::path::absolute(name).map_err(unread)?;
    let stream = cfg!(windows)
        && named
            .file_name()
            .is_some_and(|last| last.to_string_lossy().contains(':'));
    if stream || covered(&lists, &named)? {
        return denied();
    }
    if !fs::metadata(&named).map_err(unread)?.is_file() {
        return refuse(format!("{name} is not a file"));
    }
    let real = fs::canonicalize(&named).map_err(unread)?;
    if covered(&lists, &real)? {
        return denied();
    }
    text(File::open(real).map_err(unread)?, name)
}

fn text(source: impl Read, name: &str) -> Result<String> {
    let mut bytes = Vec::new();
    source
        .take(BODY_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|cause| Error::Refused(format!("cannot read {name}: {cause}")))?;
    if bytes.len() > BODY_BYTES {
        return refuse(format!("{name} has more than {BODY_BYTES} bytes"));
    }
    let Ok(text) = String::from_utf8(bytes) else {
        return refuse(format!("{name} is not UTF-8 text; save it as UTF-8"));
    };
    let text = text.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    let text = text.trim_end_matches('\n');
    if text.trim().is_empty() {
        return refuse(format!("{name} is empty"));
    }
    Ok(text.to_string())
}

fn lists(ledger: &Path) -> Result<Vec<Vec<String>>> {
    let own = ledger.with_file_name("praxis/departments/core/deny.json");
    let own = match fs::read_to_string(&own) {
        Ok(text) => text,
        Err(cause) if cause.kind() == ErrorKind::NotFound => "[]".into(),
        Err(cause) => return refuse(format!("cannot read {}: {cause}", own.display())),
    };
    let memory = Connection::open_in_memory()?;
    let mut items = memory.prepare(sql::ITEMS)?;
    let mut lists = Vec::new();
    for list in [SHIPPED, own.trim_start_matches('\u{feff}')] {
        let found = items.query_map([list], |row| row.get(0))?;
        lists.push(found.collect::<rusqlite::Result<Vec<String>>>()?);
    }
    Ok(lists)
}

fn slashed(path: &Path) -> String {
    let text = path.to_string_lossy().replace('\\', "/");
    let text = match text.strip_prefix("//?/UNC/") {
        Some(share) => format!("//{share}"),
        None => text.strip_prefix("//?/").unwrap_or(&text).to_string(),
    };
    match text.split_once(':') {
        Some((drive, rest)) if drive.len() == 1 => format!("/{drive}{rest}"),
        _ => text,
    }
}

fn homes() -> Vec<String> {
    let name = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    let Some(home) = std::env::var_os(name).filter(|home| !home.is_empty()) else {
        return Vec::new();
    };
    let home = Path::new(&home);
    let real = fs::canonicalize(home).ok();
    let found = [Some(home.to_path_buf()), real].into_iter().flatten();
    found
        .map(|home| slashed(&home).trim_end_matches('/').to_string())
        .collect()
}

fn covered(lists: &[Vec<String>], path: &Path) -> Result<bool> {
    let path = slashed(path);
    let homes = homes();
    for list in lists {
        let mut covered = false;
        for line in list {
            let Some(rule) = line
                .strip_prefix("Read(")
                .and_then(|line| line.strip_suffix(')'))
            else {
                continue;
            };
            let (rule, back) = match rule.strip_prefix('!') {
                Some(rule) => (rule, true),
                None => (rule, false),
            };
            for shape in shapes(rule, &homes) {
                let found = Regex::new(&shape)
                    .map_err(|cause| Error::Refused(format!("deny line {line}: {cause}")))?;
                if found.is_match(&path) {
                    covered = !back;
                }
            }
        }
        if covered {
            return Ok(true);
        }
    }
    Ok(false)
}

fn shapes(rule: &str, homes: &[String]) -> Vec<String> {
    let whole = |start: String, rest: &str| format!("(?i){start}{}(?:/.*)?$", glob(rest));
    if let Some(rest) = rule.strip_prefix("//") {
        return vec![whole("^/".into(), rest)];
    }
    if let Some(rest) = rule.strip_prefix("~/") {
        return homes
            .iter()
            .map(|home| whole(format!("^{}/", regex::escape(home)), rest))
            .collect();
    }
    let rest = rule.trim_start_matches("./").trim_start_matches('/');
    vec![whole("(?:^|/)".into(), rest)]
}

fn glob(rule: &str) -> String {
    let mut out = String::new();
    let mut rest = rule;
    while let Some(letter) = rest.chars().next() {
        let (found, taken) = if rest.starts_with("**/") {
            ("(?:.*/)?".to_string(), 3)
        } else if rest.starts_with("**") {
            (".*".to_string(), 2)
        } else if letter == '*' {
            ("[^/]*".to_string(), 1)
        } else if letter == '?' {
            ("[^/]".to_string(), 1)
        } else {
            let taken = letter.len_utf8();
            (regex::escape(&rest[..taken]), taken)
        };
        out.push_str(&found);
        rest = &rest[taken..];
    }
    out
}
