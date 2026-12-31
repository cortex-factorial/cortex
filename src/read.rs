use std::collections::BTreeSet;
use std::fmt::Write;
use std::fs;
use std::path::{Component, Path, PathBuf};

use rusqlite::{Connection, OptionalExtension, params, params_from_iter};

use crate::{
    Error, RETIRE, Result, Row, State, Who, refuse, require_room, row, sql, state_after, ticket,
};

const BODY_LIMIT: usize = 1500;
const HIT_LIMIT: usize = 700;
const LINE_LIMIT: usize = 110;
const SKILL_LIMIT: usize = 80;
const LS_PAGE: usize = 12;
const FIND_PAGE: usize = 5;
const GOOD_HITS: usize = 50;
const SHOWN_WHOLE: usize = 2;
const ME_TICKETS: usize = 8;
const KINDS: [&str; 12] = [
    "decision", "fact", "incident", "said", "set", "issue", "accept", "deliver", "wait", "check",
    "reject", "cancel",
];

const STEPS: [&str; 6] = ["accept", "deliver", "wait", "check", "reject", "cancel"];
const FIND_WORDS: usize = 200;

#[derive(Debug, Clone, Copy, Default)]
pub struct Filter<'a> {
    pub kind: Option<&'a str>,
    pub room: Option<&'a str>,
    pub old: bool,
}

impl<'a> Filter<'a> {
    fn checked(&self) -> Result<(&'a str, &'a str)> {
        if let Some(kind) = self.kind.filter(|kind| !KINDS.contains(kind)) {
            let (last, rest) = KINDS.split_last().unwrap_or((&"", &[]));
            return refuse(format!(
                "--kind {kind} is not one; use {} or {last}",
                rest.join(", ")
            ));
        }
        if self.room.is_some_and(|room| room.trim().is_empty()) {
            return refuse("missing or blank: --room; name a room");
        }
        Ok((self.kind.unwrap_or(""), self.room.unwrap_or("")))
    }
}

fn cut(text: &str, limit: usize) -> (String, usize) {
    match text.char_indices().nth(limit) {
        Some((end, _)) => (text[..end].to_string(), text[end..].chars().count()),
        None => (text.to_string(), 0),
    }
}

fn one_line(text: &str) -> String {
    short(text, LINE_LIMIT)
}

fn short(text: &str, limit: usize) -> String {
    let (start, more) = cut(text, limit);
    let start = start.replace(char::is_control, " ");
    if more > 0 {
        format!("{start}…")
    } else {
        start
    }
}

fn headline(row: &Row) -> String {
    let words = if row.title.is_empty() {
        &row.body
    } else {
        &row.title
    };
    let day = row.at.get(..10).unwrap_or(&row.at);
    format!("{}  {day}  {}  {}", row.id, row.kind, one_line(words))
}

fn replaced(ledger: &Connection, row: &Row) -> Result<String> {
    let Some(key) = &row.key else {
        return Ok(String::new());
    };
    let newer: Option<i64> =
        ledger.query_row(sql::NEWER_OF_KEY, params![key, row.id], |row| row.get(0))?;
    Ok(newer.map_or_else(String::new, |newer| format!("  (replaced by {newer})")))
}

fn later_words(ledger: &Connection, row: &Row) -> Result<String> {
    if row.kind != "said" {
        return Ok(String::new());
    }
    let count: i64 = ledger.query_row(sql::SAID_AFTER, [row.id], |row| row.get(0))?;
    let many = if count == 1 { "" } else { "s" };
    Ok(if count == 0 {
        String::new()
    } else {
        format!("  (raw words; {count} later message{many} may change them: cotx find --kind said)")
    })
}

fn long(out: &mut String, label: &str, text: &str, id: i64, all: bool) {
    if text.is_empty() {
        return;
    }
    let (start, more) = cut(text, if all { usize::MAX } else { BODY_LIMIT });
    let _ = write!(out, "\n{label}{start}");
    if more > 0 {
        let _ = write!(out, "\n… {more} characters more: cotx get {id} --all");
    }
}

pub fn get<S: AsRef<str>>(ledger: &Connection, asked: &[S], all: bool) -> Result<String> {
    if let [what] = asked {
        return one(ledger, what.as_ref(), all);
    }
    let mut found = 0;
    let mut pages = Vec::with_capacity(asked.len());
    let mut lost = None;
    for what in asked {
        let what = what.as_ref();
        let page = match one(ledger, what, all) {
            Ok(page) => {
                found += 1;
                page
            }
            Err(Error::Refused(why)) => {
                let line = Error::Refused(why.clone()).to_string();
                lost.get_or_insert(why);
                line
            }
            Err(other) => return Err(other),
        };
        pages.push(format!("== {what}\n{page}"));
    }
    match lost {
        Some(why) if found == 0 => refuse(why),
        _ => Ok(pages.join("\n\n")),
    }
}

fn one(ledger: &Connection, what: &str, all: bool) -> Result<String> {
    let number = what.parse::<i64>();
    let found = match number {
        Ok(id) => row(ledger, id)?,
        Err(_) => ledger
            .query_row(sql::NEWEST_OF_KEY, [what], Row::from)
            .optional()?,
    };
    let Some(found) = found else {
        return refuse(format!("no row or key {what}; try cotx find or cotx ls"));
    };
    let id = found.id;
    let mut out = format!(
        "{id}  {}  {}  {}  {}",
        found.at, found.room, found.kind, found.path
    );
    if !found.title.is_empty() {
        let _ = write!(out, "\n{}", found.title);
    }
    out.push_str(&later_words(ledger, &found)?);
    let retired = found.kind == RETIRE;
    if let Some(key) = &found.key {
        let _ = write!(out, "\nkey: {key}");
        if number.is_ok() {
            let newer: Option<i64> =
                ledger.query_row(sql::NEWER_OF_KEY, params![key, id], |row| row.get(0))?;
            if let Some(newer) = newer {
                let _ = write!(out, "\nreplaced by {newer}: cotx get {newer}");
            }
        }
        let (older, last): (i64, Option<i64>) =
            ledger.query_row(sql::OLDER_OF_KEY, params![key, id], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })?;
        if let Some(last) = last {
            let _ = write!(out, "\n{older} older, the last of them: cotx get {last}");
        }
    }
    if let Some(of) = found.ticket {
        let _ = write!(out, "\nstep of ticket {of}: cotx get {of}");
    }
    if let Some(receiver) = &found.receiver {
        let state = ticket(ledger, id)?.state.word();
        let _ = write!(out, "\nto: {receiver}  state: {state}");
    }
    if let Some(uat) = &found.uat {
        long(&mut out, "uat: ", uat, id, all);
    }
    if retired {
        out.push_str("\nretired; cotx set brings it back");
        long(&mut out, "why: ", &found.body, id, all);
        return Ok(out);
    }
    let skill = found.key.as_ref().filter(|key| key.starts_with("skill:"));
    let current = replaced(ledger, &found)?.is_empty();
    match skill
        .filter(|_| current)
        .and_then(|_| manual(ledger, &found.body))
    {
        Some((folder, text)) => {
            let noted = found.body.lines().map(str::trim);
            for line in noted.filter(|line| !line.starts_with("open: ") && !text.contains(line)) {
                let _ = write!(out, "\n{line}");
            }
            let folder = shown(&folder);
            let _ = write!(out, "\nfolder of its files: {folder}\n{}", text.trim_end());
        }
        None => long(&mut out, "", &found.body, id, all),
    }
    if found.receiver.is_some() {
        let mut steps = ledger.prepare(sql::STEPS)?;
        for step in steps.query_map([id], Row::from)? {
            let step = step?;
            let _ = write!(
                out,
                "\n  {}  {}  {}  {}  {}",
                step.id,
                step.at,
                step.room,
                step.kind,
                one_line(&step.body)
            );
        }
    }
    Ok(out)
}

fn shown(folder: &Path) -> String {
    let text = folder.display().to_string();
    if cfg!(windows) {
        text.replace('\\', "/")
    } else {
        text
    }
}

fn beside(ledger: &Connection) -> Option<&Path> {
    Path::new(ledger.path()?).parent()
}

fn manual(ledger: &Connection, body: &str) -> Option<(PathBuf, String)> {
    let named = body
        .lines()
        .find_map(|line| line.strip_prefix("open: .cotx/"))?;
    let named = Path::new(named);
    let plain = named.components().all(
        |part| matches!(part, Component::Normal(name) if !name.to_string_lossy().contains(':')),
    );
    if !plain || !named.starts_with("skills") || named.file_name()? != "SKILL.md" {
        return None;
    }
    let mut page = beside(ledger)?.to_path_buf();
    page.extend(named.components());
    let text = String::from_utf8_lossy(&fs::read(&page).ok()?).into_owned();
    page.pop();
    Some((page, text))
}

pub fn ls(ledger: &Connection, path: &str, page: usize, filter: Filter) -> Result<String> {
    let (kind, room) = filter.checked()?;
    if STEPS.contains(&kind) {
        return refuse(format!(
            "ls lists tickets, not their steps; use --kind issue, or cotx find \"<words>\" --kind {kind}"
        ));
    }
    let old = filter.old;
    let path = path.trim_end_matches('/');
    let (skip, low, high) = if path.is_empty() {
        (1, String::new(), char::MAX.to_string())
    } else {
        (
            path.chars().count() + 2,
            format!("{path}/"),
            format!("{path}0"),
        )
    };
    let branches = ledger
        .prepare(sql::BRANCHES)?
        .query_map(params![skip as i64, low, high, old, kind, room], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let start = page.saturating_sub(1).saturating_mul(LS_PAGE);
    let mut lines: Vec<String> = branches
        .iter()
        .skip(start)
        .take(LS_PAGE)
        .map(|(part, count)| format!("  {part}/  {count}"))
        .collect();
    let room_left = LS_PAGE - lines.len();
    let offset = start.saturating_sub(branches.len());
    let mut rows = ledger.prepare(sql::ROWS_AT)?;
    let offset = i64::try_from(offset).unwrap_or(i64::MAX);
    let found = rows
        .query_map(
            params![path, room_left as i64 + 1, offset, old, kind, room],
            Row::from,
        )?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let more = branches.len() > start.saturating_add(LS_PAGE) || found.len() > room_left;
    for row in found.iter().take(room_left) {
        lines.push(format!("  {}{}", headline(row), replaced(ledger, row)?));
    }
    let name = if path.is_empty() { "the ledger" } else { path };
    if lines.is_empty() {
        return Ok(format!(
            "nothing at {name}, page {page}; try cotx ls or cotx find"
        ));
    }
    if more {
        let mut next = if path.contains(char::is_whitespace) {
            format!("more: cotx ls \"{path}\"")
        } else {
            format!("more: cotx ls {path}")
        };
        for (name, value) in [("--kind", kind), ("--room", room)] {
            if !value.is_empty() {
                let _ = write!(next, " {name} {value}");
            }
        }
        if old {
            next.push_str(" --old");
        }
        lines.push(format!("{next} --page {}", page + 1));
    }
    Ok(format!("{name}\n{}", lines.join("\n")))
}

pub fn find(
    ledger: &Connection,
    words: &str,
    under: &str,
    page: usize,
    filter: Filter,
) -> Result<String> {
    let (kind, room) = filter.checked()?;
    let old = filter.old;
    let (long_words, short_words): (Vec<&str>, Vec<&str>) = words
        .split_whitespace()
        .partition(|word| word.chars().count() >= 3);
    let under = under.trim_end_matches('/');
    let no_words = long_words.is_empty() && short_words.is_empty();
    if no_words && under.trim().is_empty() && kind.is_empty() && room.is_empty() {
        return refuse(
            "no words to find; write cotx find \"<words>\" or give --in, --kind or --room",
        );
    }
    if long_words.len() + short_words.len() > FIND_WORDS {
        return refuse(format!("find takes at most {FIND_WORDS} words"));
    }
    let mut hits = search(ledger, &long_words, &short_words, under, true, filter)?;
    let near = !no_words && hits.is_empty();
    if near {
        hits = search(ledger, &long_words, &short_words, under, false, filter)?;
    } else if !no_words {
        let good = hits.len().min(GOOD_HITS);
        hits[..good].sort_by_key(|(_, decision)| !decision);
    }
    let older = (hits.is_empty() || near)
        && !old
        && !search(
            ledger,
            &long_words,
            &short_words,
            under,
            true,
            Filter {
                old: true,
                ..filter
            },
        )?
        .is_empty();
    let older = if older {
        if no_words {
            "\nan older text of a key matches: add --old"
        } else {
            "\nan older text of a key has them all: add --old"
        }
    } else {
        ""
    };
    let start = page.saturating_sub(1).saturating_mul(FIND_PAGE);
    if hits.is_empty() {
        let wider: String = [("--in", under), ("--kind", kind), ("--room", room)]
            .iter()
            .filter(|(_, value)| !value.is_empty())
            .map(|(name, _)| format!(", no {name}"))
            .collect();
        if no_words {
            let drop = wider.strip_prefix(", ").unwrap_or("");
            return Ok(format!("nothing matches; try {drop}, or cotx ls{older}"));
        }
        return Ok(format!(
            "nothing has all of: {words}; try fewer words, another language{wider}, or cotx ls{older}"
        ));
    }
    if start >= hits.len() {
        return Ok(format!(
            "{} found, no page {page}; try a lower --page",
            hits.len()
        ));
    }
    let mut out = if near {
        format!(
            "nothing has all of: {words}{older}\nnear matches, each holds only some of the words:"
        )
    } else {
        format!("{} found", hits.len())
    };
    for (place, (id, _)) in hits.iter().enumerate().skip(start).take(FIND_PAGE) {
        let Some(hit) = row(ledger, *id)? else {
            continue;
        };
        let _ = write!(out, "\n{}  [{}]", headline(&hit), hit.path);
        out.push_str(&replaced(ledger, &hit)?);
        out.push_str(&later_words(ledger, &hit)?);
        if !near && place < SHOWN_WHOLE {
            let uat = hit.uat.map(|uat| format!("uat: {uat}\n"));
            let text = uat.unwrap_or_default() + &hit.body;
            let (start, more) = cut(&text, HIT_LIMIT);
            if !start.is_empty() {
                let _ = write!(out, "\n{start}");
            }
            if more > 0 {
                let _ = write!(out, "\n… {more} characters more: cotx get {id} --all");
            }
        }
    }
    let left = hits.len().saturating_sub(start + FIND_PAGE);
    if left > 0 {
        let _ = write!(out, "\n{left} more: add --page {}", page + 1);
    }
    Ok(out)
}

type Hit = (i64, bool);

fn sought(word: &str, every: bool) -> Vec<String> {
    let mut sought = vec![word.to_string()];
    let letters: Vec<char> = word.chars().collect();
    let thai = |letter: &char| ('\u{0E00}'..='\u{0E7F}').contains(letter);
    if !every && letters.len() > 3 && letters.iter().any(thai) {
        sought.extend(letters.windows(3).map(|three| three.iter().collect()));
    }
    sought
}

fn search(
    ledger: &Connection,
    long_words: &[&str],
    short_words: &[&str],
    under: &str,
    every: bool,
    filter: Filter,
) -> Result<Vec<Hit>> {
    let wanted: Vec<String> = long_words
        .iter()
        .flat_map(|word| sought(word, every))
        .map(|word| format!("\"{}\"", word.replace('"', "\"\"")))
        .collect();
    let wanted = wanted.join(if every { " AND " } else { " OR " });
    let (kind, room) = filter.checked()?;
    let values = [wanted.as_str(), under, kind, room]
        .into_iter()
        .chain(short_words.iter().copied());
    let hits = ledger
        .prepare(&sql::find(
            !long_words.is_empty(),
            short_words.len(),
            every,
            filter.old,
        ))?
        .query_map(params_from_iter(values), |row| {
            Ok((row.get(0)?, row.get::<_, String>(1)? == "decision"))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    if hits.is_empty() && !every && !long_words.is_empty() && !short_words.is_empty() {
        return search(ledger, &[], short_words, under, every, filter);
    }
    Ok(hits)
}

pub fn me(ledger: &Connection, room: &str) -> Result<String> {
    card(ledger, room, None)
}

pub(crate) fn start_card(ledger: &Connection, room: &str, budget: usize) -> Result<String> {
    card(ledger, room, Some(budget))
}

const CARD_LINE: usize = 900;
const CARD_PERMISSION: usize = 2000;
const SETTLED_LINE: usize = 160;
const SETTLED_BUDGET: usize = 4000;
const SETTLED_ROWS: usize = SETTLED_BUDGET / 20;
const SETTLED_HEAD: &str = "settled in any room, newest first, a newer line wins; answer from a line, cotx get <id> for who, why and conditions, open work files only for what is not here:";
const CARD_PARTS: [&str; 8] = [
    "",
    "tickets",
    "permission rules",
    "added or changed rules",
    "room rules",
    "flows",
    "shared rules",
    "skills",
];
const PART_TICKET: usize = 1;
const PART_PERMISSION: usize = 2;
const PART_ADDED: usize = 3;
const PART_ROOM: usize = 4;
const PART_FLOW: usize = 5;
const PART_SHARED: usize = 6;
const PART_SKILL: usize = 7;

struct Item {
    part: usize,
    newest: i64,
    text: String,
}

fn card(ledger: &Connection, room: &str, budget: Option<usize>) -> Result<String> {
    if room.trim().is_empty() {
        return refuse("missing or blank: --as; name your room");
    }
    require_room(ledger, room)?;
    let own = ledger.query_row(sql::NEWEST_OF_KEY, [format!("room:{room}")], Row::from)?;
    let mut out = format!("{room}: {}", own.title);
    let home = beside(ledger).and_then(Path::parent);
    if let Some(folder) = home.map(|home| home.join(&own.path))
        && folder.is_dir()
    {
        let folder = shown(&folder);
        let _ = write!(out, "\nyour folder: {folder}");
        if budget.is_some() {
            out.push_str(
                "\nthis chat is already in your folder: a path like work/ starts there, no cd",
            );
        }
    }
    long(&mut out, "", &own.body, own.id, false);
    let mut turns = turns(ledger, room)?;
    let assistant = own.body.lines().any(|line| line == "kind: assistant");
    if assistant {
        turns.extend(asked_elsewhere(ledger, room)?);
    }
    if assistant {
        let rooms = crate::install::new_gaps(ledger)?;
        if !rooms.is_empty() {
            let _ = write!(
                out,
                "\nhooks of Cortex are not in place in {}: rule:{room}/hooks",
                rooms.join(", ")
            );
        }
    }
    if turns.is_empty() {
        out.push_str("\nno ticket waits for you");
    }
    let shown = budget.map_or(turns.len(), |_| turns.len().min(ME_TICKETS));
    let mut omitted = [0; CARD_PARTS.len()];
    omitted[PART_TICKET] = turns.len() - shown;
    let item = |part, text| Item {
        part,
        newest: 0,
        text,
    };
    let mut items: Vec<Item> = turns
        .into_iter()
        .take(shown)
        .map(|line| item(PART_TICKET, line))
        .collect();
    let whole_line = |key: &str, text: &str, limit: usize| {
        let text = text.replace(char::is_control, " ");
        let (start, more) = cut(&text, budget.map_or(usize::MAX, |_| limit));
        if more > 0 {
            format!("{start}… cotx get {key} --all")
        } else {
            start
        }
    };
    let mut keys = ledger.prepare(sql::KEYS_FOR_ROOM)?;
    let known_as = alias(&own.body);
    let (mut named, mut used) = (BTreeSet::new(), BTreeSet::new());
    for kind in ["flow", "skill", "rule"] {
        let mine = format!("{kind}:{room}/");
        let values = params![
            format!("{kind}:"),
            format!("{kind};"),
            mine,
            mine.chars().count() as i64
        ];
        let mut lines = keys
            .query_map(values, |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        lines.retain(|(key, ..)| {
            let name = key.strip_prefix(&mine).unwrap_or_default();
            kind != "skill" || !named.contains(name) || used.contains(name)
        });
        if kind == "skill" && !lines.is_empty() {
            items.push(item(0, format!("skills: cotx get skill:{room}/<name>")));
        }
        let mut found = Vec::new();
        for (key, title, body) in &lines {
            let for_lead =
                known_as == "worker" && body.lines().any(|line| line == "for: orchestrator");
            let whole = kind == "rule" && key.starts_with(&mine) && !body.is_empty() && !for_lead;
            let permission = kind == "rule" && *key == format!("{mine}permission");
            let limit = if permission {
                CARD_PERMISSION
            } else {
                CARD_LINE
            };
            let words = match kind {
                _ if whole => whole_line(key, body, limit),
                "skill" if key.contains('/') => short(title, SKILL_LIMIT),
                "skill" => title.replace(char::is_control, " "),
                _ => one_line(title),
            };
            let mut entry = item(PART_SKILL, format!("{key}  {words}"));
            if kind == "rule" {
                let row = ledger.query_row(sql::NEWEST_OF_KEY, [key], Row::from)?;
                entry.part = if permission {
                    PART_PERMISSION
                } else if row.room != "cotx" {
                    entry.newest = row.id;
                    PART_ADDED
                } else if key.starts_with(&mine) {
                    PART_ROOM
                } else {
                    PART_SHARED
                };
            }
            if kind != "flow" {
                found.push(entry);
                continue;
            }
            entry.part = PART_FLOW;
            let steps = steps(body);
            let part = |step: &Step| step.who == room || step.who == known_as;
            for step in steps.iter().filter(|step| !step.skill.is_empty()) {
                named.insert(step.skill.to_string());
                if part(step) {
                    used.insert(step.skill.to_string());
                }
            }
            if steps.iter().any(part) {
                let line: Vec<String> = steps
                    .iter()
                    .map(|step| match step.skill {
                        "" => format!("{} {}", step.name, step.who),
                        skill => format!("{} {} ({skill})", step.name, step.who),
                    })
                    .collect();
                let line = whole_line(key, &line.join(" > "), CARD_LINE);
                let _ = write!(entry.text, "\n  {line}");
            }
            found.push(entry);
        }
        found.sort_by_key(|entry| (entry.part, -entry.newest));
        items.append(&mut found);
    }
    let card = fit(room, out, &items, omitted, budget);
    with_settled(ledger, card, budget)
}

fn with_settled(ledger: &Connection, mut card: String, budget: Option<usize>) -> Result<String> {
    let mut settled = ledger.prepare(sql::SETTLED)?;
    let rows = settled
        .query_map([SETTLED_ROWS as i64], |row| {
            let (id, title): (i64, String) = (row.get(0)?, row.get(1)?);
            let line = format!("{id}  {}", short(&title, SETTLED_LINE));
            Ok((line, row.get::<_, i64>(2)? as usize))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let Some(&(_, all)) = rows.first() else {
        return Ok(card);
    };
    let older = |count: usize| format!("\n{count} older not shown: cotx find \"<words>\"");
    let taken = card.chars().count() + SETTLED_HEAD.len() + 1 + older(all).len();
    let free = budget.map_or(SETTLED_BUDGET, |limit| {
        limit.saturating_sub(taken).min(SETTLED_BUDGET)
    });
    let (mut block, mut used, mut shown) = (String::new(), 0, 0);
    for (line, _) in &rows {
        used += line.chars().count() + 1;
        if used > free {
            break;
        }
        let _ = write!(block, "\n{line}");
        shown += 1;
    }
    if shown > 0 {
        let _ = write!(card, "\n{SETTLED_HEAD}{block}");
    }
    let left = all - shown;
    let note = older(left);
    if left > 0 && budget.is_none_or(|limit| card.chars().count() + note.len() <= limit) {
        card.push_str(&note);
    }
    Ok(card)
}

fn left_out(room: &str, omitted: &[usize; CARD_PARTS.len()]) -> String {
    let parts: Vec<String> = CARD_PARTS
        .iter()
        .zip(omitted)
        .filter(|(_, count)| **count > 0)
        .map(|(name, count)| format!("{name} {count}"))
        .collect();
    format!(
        "left out of this card: {}. See everything: cotx me --as {room}",
        parts.join(", ")
    )
}

fn fit(
    room: &str,
    mut out: String,
    items: &[Item],
    mut omitted: [usize; CARD_PARTS.len()],
    budget: Option<usize>,
) -> String {
    let size = |text: &str| text.chars().count() + 1;
    let whole = out.chars().count() + items.iter().map(|item| size(&item.text)).sum::<usize>();
    let all_fit = budget.is_none_or(|limit| whole <= limit && omitted[PART_TICKET] == 0);
    let mut taken = vec![all_fit; items.len()];
    if let Some(limit) = budget.filter(|_| !all_fit) {
        let mut worst = omitted;
        for item in items {
            worst[item.part] += 1;
        }
        worst[0] = 0;
        let mut used = out.chars().count() + size(&left_out(room, &worst));
        let mut order: Vec<usize> = (0..items.len()).collect();
        order.sort_by_key(|at| items[*at].part);
        for at in order {
            let need = size(&items[at].text);
            if items[at].part == 0 || used + need <= limit {
                taken[at] = true;
                used += need;
            } else {
                omitted[items[at].part] += 1;
            }
        }
    }
    for (item, _) in items.iter().zip(&taken).filter(|(_, taken)| **taken) {
        out.push('\n');
        out.push_str(&item.text);
    }
    if omitted.iter().any(|count| *count > 0) {
        out.push('\n');
        out.push_str(&left_out(room, &omitted));
    }
    out
}

struct Step<'a> {
    name: &'a str,
    who: &'a str,
    skill: &'a str,
}

fn steps(body: &str) -> Vec<Step<'_>> {
    body.lines()
        .filter_map(|line| {
            let word = |name: &str| {
                let (_, rest) = line.split_once(name)?;
                Some(rest.split(" | ").next().unwrap_or(rest))
            };
            Some(Step {
                name: line.split(" | ").next()?,
                who: word(" | who: ")?,
                skill: word(" | skill: ").unwrap_or(""),
            })
        })
        .collect()
}

fn alias(card: &str) -> &'static str {
    match card.lines().find_map(|line| line.strip_prefix("kind: ")) {
        Some("[HQ]") => "lead",
        Some("child room") => "worker",
        Some("orchestrator") => "orchestrator",
        _ => "",
    }
}

fn asked_elsewhere(ledger: &Connection, room: &str) -> Result<Vec<String>> {
    let mut asked = ledger.prepare(sql::ASKED_ELSEWHERE)?;
    let lines = asked.query_map([room], |row| {
        let (id, asker): (i64, String) = (row.get(0)?, row.get(1)?);
        let question = one_line(&row.get::<_, String>(2)?);
        Ok(format!(
            "{id}  the owner is asked in the chat of {asker}: {question}"
        ))
    })?;
    Ok(lines.collect::<rusqlite::Result<Vec<_>>>()?)
}

fn turns(ledger: &Connection, room: &str) -> Result<Vec<String>> {
    let mut tickets = ledger.prepare(sql::TICKETS_OF_ROOM)?;
    let found = tickets.query_map([room], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
            row.get::<_, Option<String>>(4)?,
        ))
    })?;
    let mut lines = Vec::new();
    for ticket in found {
        let (id, title, issuer, receiver, step) = ticket?;
        let state = match step {
            Some(word) => state_after(id, &word)?,
            None => State::Issued,
        };
        let Some((who, next)) = state.turn() else {
            continue;
        };
        let whose = match who {
            Who::Issuer => issuer,
            Who::Receiver => receiver,
        };
        if whose == room {
            lines.push(format!("{id}  {}  -> {next}", one_line(&title)));
        }
    }
    Ok(lines)
}
