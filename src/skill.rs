use std::collections::BTreeMap;
use std::fs;
use std::io::Error as Io;
use std::path::{Path, PathBuf};

use rusqlite::{Connection, OptionalExtension, TransactionBehavior};

use crate::{Entry, Error, Kind, RETIRE, Result, Row, TITLE_LIMIT, mask, open, put, refuse, sql};

const DEPTH: usize = 4;

pub(crate) struct Card {
    pub title: String,
    pub body: String,
}

pub(crate) fn card(folder: &Path, place: &str) -> Result<Card> {
    let page = folder.join("SKILL.md");
    let bytes =
        fs::read(&page).map_err(|cause| Error::Refused(format!("{}: {cause}", page.display())))?;
    let text = String::from_utf8_lossy(&bytes);
    let about = about(&text).unwrap_or_else(|| place.to_string());
    Ok(Card {
        title: about.chars().take(TITLE_LIMIT).collect(),
        body: format!("{about}\nopen: .cotx/skills/{place}/SKILL.md"),
    })
}

fn about(text: &str) -> Option<String> {
    let mut lines = text.trim_start_matches('\u{feff}').lines();
    lines.next().filter(|line| line.trim_end() == "---")?;
    let mut lines = lines.take_while(|line| line.trim_end() != "---").peekable();
    let first = lines.find_map(|line| line.strip_prefix("description:"))?;
    let first = first.trim();
    let mut words = Vec::new();
    if !first.starts_with(['>', '|']) {
        words.push(first);
    }
    while let Some(line) =
        lines.next_if(|line| line.trim().is_empty() || line.starts_with([' ', '\t']))
    {
        words.push(line.trim());
    }
    let joined = words.join(" ");
    let whole = joined.split_whitespace().collect::<Vec<_>>().join(" ");
    let bare = ['"', '\'']
        .iter()
        .find_map(|mark| whole.strip_prefix(*mark)?.strip_suffix(*mark))
        .unwrap_or(&whole);
    (!bare.is_empty()).then(|| bare.to_string())
}

pub fn skills(file: &Path, folder: &str, name: &str) -> Result<String> {
    let lost = |cause: Io| Error::Refused(format!("skills stopped: {cause}"));
    let file = std::path::absolute(file).map_err(lost)?;
    let given = std::path::absolute(folder).map_err(lost)?;
    let pack = if name.is_empty() {
        given
            .file_name()
            .map(|last| last.to_string_lossy().to_lowercase())
            .unwrap_or_default()
    } else {
        name.to_string()
    };
    let plain = |letter: char| letter.is_ascii_lowercase() || letter.is_ascii_digit();
    if !pack.starts_with(plain) || !pack.chars().all(|letter| plain(letter) || letter == '-') {
        return refuse(format!(
            "{pack} is no name for a set of skills; give --name in small letters, digits and -"
        ));
    }
    let shelf = file.with_file_name("skills").join(&pack);
    if shelf.join("SKILL.md").exists() {
        return refuse(format!(
            "{pack} is the name of a skill; give another --name"
        ));
    }
    if given.starts_with(&shelf) || shelf.starts_with(&given) {
        return refuse("the folder and the Cortex skills folder lie in each other");
    }
    let found = look(&given).map_err(lost)?;
    if found.is_empty() {
        return refuse(format!(
            "no skills in {}; a skill is a folder with a SKILL.md",
            given.display()
        ));
    }
    let mut ledger = open(&file)?;
    let names: Vec<&str> = found.keys().map(String::as_str).collect();
    let groups = groups(&names);
    let mut rows = Vec::new();
    for (skill, from) in &found {
        let card = card(&from.from, &format!("{pack}/{skill}"))?;
        copy(&from.from, &shelf.join(skill)).map_err(lost)?;
        let group = from.shelf.as_deref().unwrap_or(groups[skill.as_str()]);
        let path = format!("home/skill/{pack}/{group}");
        rows.push((format!("skill:{pack}/{skill}"), path, card));
    }
    let transaction = ledger.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let (mut new, mut changed) = (0, 0);
    for (key, path, card) in &rows {
        match keep(&transaction, key, path, card)? {
            Kept::New => new += 1,
            Kept::Changed => changed += 1,
            Kept::Same => {}
        }
    }
    let total: i64 = transaction.query_row(
        sql::KEYS_UNDER,
        [format!("skill:{pack}/"), format!("skill:{pack}0")],
        |row| row.get(0),
    )?;
    let place = format!("home/skill/{pack}");
    let search = format!("cotx find \"<word>\" --in {place}");
    let head = Card {
        title: format!(
            "{total} more skills. Before a step, search its subject once (a language, a tool, a kind of work): {search}"
        ),
        body: format!("groups: cotx ls {place}\nfind one: {search}"),
    };
    keep(&transaction, &format!("skill:{pack}"), &place, &head)?;
    transaction.commit()?;
    let mut out = format!(
        "{pack}: {new} new, {changed} changed, {total} in the index\ngroups: cotx ls {place}\nfind one: {search}"
    );
    for part in [
        "hooks",
        ".claude/settings.json",
        ".claude-plugin/plugin.json",
    ] {
        let part = given.join(part);
        let named =
            part.is_dir() || fs::read_to_string(&part).is_ok_and(|text| text.contains("\"hooks\""));
        if named {
            out.push_str(&format!("\nhooks not taken over: {}", part.display()));
        }
    }
    Ok(out)
}

enum Kept {
    New,
    Changed,
    Same,
}

fn keep(ledger: &Connection, key: &str, path: &str, card: &Card) -> Result<Kept> {
    let old = ledger
        .query_row(sql::NEWEST_OF_KEY, [key], Row::from)
        .optional()?;
    let done = match old {
        None => Kept::New,
        Some(row) if row.kind == RETIRE => return Ok(Kept::Same),
        Some(row)
            if row.path == path
                && row.title == mask(&card.title)?
                && row.body == mask(&card.body)? =>
        {
            return Ok(Kept::Same);
        }
        Some(_) => Kept::Changed,
    };
    put(
        ledger,
        &Entry {
            room: "cotx",
            kind: Kind::Setting { key },
            path,
            title: &card.title,
            body: &card.body,
        },
    )?;
    Ok(done)
}

struct Found {
    from: PathBuf,
    shelf: Option<String>,
}

fn plain_name(path: &Path) -> String {
    let last = path.file_name().unwrap_or_default().to_string_lossy();
    last.split_whitespace().collect::<Vec<_>>().join("-")
}

fn look(given: &Path) -> std::io::Result<BTreeMap<String, Found>> {
    let mut found = BTreeMap::new();
    if given.join("SKILL.md").is_file() {
        let from = given.to_path_buf();
        found.insert(plain_name(given), Found { from, shelf: None });
        return Ok(found);
    }
    for place in ["skills", ".claude/skills", ".agents/skills", ""] {
        let root = given.join(place);
        if root.is_dir() {
            walk(&root, None, DEPTH, &mut found)?;
        }
        if !found.is_empty() {
            break;
        }
    }
    Ok(found)
}

fn walk(
    folder: &Path,
    shelf: Option<&str>,
    left: usize,
    found: &mut BTreeMap<String, Found>,
) -> std::io::Result<()> {
    let mut inner = Vec::new();
    for item in fs::read_dir(folder)? {
        let item = item?;
        let name = plain_name(&item.path());
        if item.file_type()?.is_dir() && !name.starts_with('.') && name != "node_modules" {
            inner.push((name, item.path()));
        }
    }
    inner.sort();
    for (name, from) in inner {
        if from.join("SKILL.md").is_file() {
            let shelf = shelf.map(String::from);
            let name = match (&shelf, found.contains_key(&name)) {
                (Some(shelf), true) => format!("{shelf}-{name}"),
                _ => name,
            };
            found.entry(name).or_insert(Found { from, shelf });
        } else if left > 0 {
            let shelf = if name == "skills" {
                shelf
            } else {
                Some(name.as_str())
            };
            walk(&from, shelf, left - 1, found)?;
        }
    }
    Ok(())
}

fn groups<'a>(names: &[&'a str]) -> BTreeMap<&'a str, &'a str> {
    let (mut first, mut any) = (BTreeMap::new(), BTreeMap::new());
    for name in names {
        for (place, word) in name.split('-').enumerate() {
            if place == 0 {
                *first.entry(word).or_insert(0) += 1;
            }
            *any.entry(word).or_insert(0) += 1;
        }
    }
    let group = |name: &'a str| {
        let head = name.split('-').next().unwrap_or(name);
        if first[head] > 1 {
            return head;
        }
        name.split('-')
            .filter(|word| word.len() > 2 && any[word] > 2)
            .max_by_key(|word| any[word])
            .unwrap_or("other")
    };
    names.iter().map(|name| (*name, group(name))).collect()
}

fn copy(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for item in fs::read_dir(from)? {
        let item = item?;
        let kind = item.file_type()?;
        if kind.is_dir() {
            copy(&item.path(), &to.join(item.file_name()))?;
        } else if kind.is_file() {
            fs::copy(item.path(), to.join(item.file_name()))?;
        }
    }
    Ok(())
}
