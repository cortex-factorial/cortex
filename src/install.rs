use std::collections::BTreeSet;
use std::fs;
use std::io::{Error as Io, ErrorKind};
use std::path::Path;

use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

use crate::skill::card;
use crate::{Entry, Error, Kind, Result, TITLE_LIMIT, create, open, put, refuse, sql};

pub fn init(file: &Path, names: &[String]) -> Result<String> {
    let lost = |cause: Io| Error::Refused(format!("init stopped: {cause}"));
    let file = std::path::absolute(file).map_err(lost)?;
    let praxis = file.with_file_name("praxis");
    let departments = praxis.join("departments");
    let memory = Connection::open_in_memory()?;
    if names.is_empty() {
        let mut sets = Vec::new();
        for item in fs::read_dir(&praxis).into_iter().flatten() {
            let path = item.map_err(lost)?.path();
            if let Some(name) = path.file_stem()
                && path.extension().is_some_and(|end| end == "json")
            {
                let values = [
                    &fs::read_to_string(&path).map_err(lost)?,
                    &name.to_string_lossy().into_owned(),
                ];
                sets.push(memory.query_row(sql::PRAXIS, values, |row| row.get::<_, String>(0))?);
            }
        }
        let mut list = Vec::new();
        for item in fs::read_dir(&departments).map_err(lost)? {
            let name = item
                .map_err(lost)?
                .file_name()
                .to_string_lossy()
                .into_owned();
            let agent = fs::read_to_string(departments.join(&name).join("agent.json"));
            if let Ok(agent) = agent
                && !["myelin", "orc"].contains(&name.as_str())
            {
                list.push(memory.query_row(sql::DEPARTMENT, [&agent, &name], |row| {
                    row.get::<_, String>(0)
                })?);
            }
        }
        sets.sort();
        list.sort();
        sets.insert(0, "praxis:".to_string());
        sets.push("department:".to_string());
        sets.append(&mut list);
        sets.push("choose: cotx init <name> [<name> ...]".to_string());
        return Ok(sets.join("\n"));
    }
    let there = |name: &str| departments.join(name).join("agent.json").is_file();
    let mut chosen = BTreeSet::from(["core", "myelin", "orc"].map(String::from));
    for name in names {
        match fs::read_to_string(praxis.join(format!("{name}.json"))) {
            Ok(_) if there(name) => {
                return refuse(format!("{name} is a praxis and a department; rename one"));
            }
            Ok(text) => {
                for part in memory
                    .prepare(sql::PARTS)?
                    .query_map([text], |row| row.get::<_, String>(0))?
                {
                    let part = part?;
                    if !there(&part) {
                        return refuse(format!("praxis {name}: no department {part}"));
                    }
                    chosen.insert(part);
                }
            }
            Err(cause) if cause.kind() != ErrorKind::NotFound => return Err(lost(cause)),
            Err(_) if there(name) => {
                chosen.insert(name.clone());
            }
            Err(_) => {
                return refuse(format!(
                    "no praxis or department {name}; cotx init lists them"
                ));
            }
        }
    }
    if !file.exists() {
        create(&file)?;
    }
    let mut ledger = open(&file)?;
    let home = file.parent().and_then(Path::parent).unwrap_or(&file);
    let (mut report, mut folders) = (Vec::new(), Vec::new());
    for name in chosen {
        report.push(load(&mut ledger, &file, &name, &mut folders)?);
    }
    let (text, _) = wanted_settings(&file)?;
    for folder in &folders {
        report.extend(settings(&home.join(folder), &text)?);
    }
    let guide = home.join("CLAUDE.md");
    if guide.exists() {
        report.push("CLAUDE.md is there; left as it is".to_string());
    } else {
        fs::copy(departments.join("CLAUDE.template.md"), guide).map_err(lost)?;
    }
    report.push("open a chat in:".to_string());
    report.extend(
        folders
            .iter()
            .map(|folder| home.join(folder).display().to_string()),
    );
    Ok(report.join("\n"))
}

fn load(
    ledger: &mut Connection,
    file: &Path,
    name: &str,
    folders: &mut Vec<String>,
) -> Result<String> {
    let lost = |cause: Io| Error::Refused(format!("loading {name} stopped: {cause}"));
    let from = file.with_file_name("praxis").join("departments").join(name);
    let home = file.parent().and_then(Path::parent).unwrap_or(file);
    let read = |part: &str| match fs::read_to_string(from.join(part)) {
        Ok(text) => Ok(Some(text)),
        Err(cause) if cause.kind() == ErrorKind::NotFound => Ok(None),
        Err(cause) => Err(lost(cause)),
    };
    let mut flows = Vec::new();
    for item in fs::read_dir(from.join("flow")).into_iter().flatten() {
        flows.push(fs::read_to_string(item.map_err(lost)?.path()).map_err(lost)?);
    }
    flows.sort();
    let values = params![
        read("agent.json")?.unwrap_or_else(|| "{}".into()),
        read("rule.json")?.unwrap_or_else(|| "[]".into()),
        format!("[{}]", flows.join(",")),
        read("permission.json")?,
        read("tool.json")?,
        TITLE_LIMIT as i64
    ];
    let transaction = ledger.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let mut rows = transaction
        .prepare(sql::DEPARTMENT_ROWS)?
        .query_map(values, |row| row.try_into())?
        .collect::<rusqlite::Result<Vec<(String, String, String, String)>>>()?;
    let rooms: Vec<String> = rows
        .iter()
        .filter_map(|(key, ..)| key.strip_prefix("room:").map(String::from))
        .collect();
    let wanted = transaction
        .prepare(sql::ITEMS)?
        .query_map(
            [read("skill.json")?.unwrap_or_else(|| "[]".into())],
            |row| row.get(0),
        )?
        .collect::<rusqlite::Result<Vec<String>>>()?;
    for skill in &wanted {
        let card = card(&file.with_file_name("skills").join(skill), skill)?;
        rows.extend(rooms.iter().map(|room| {
            let key = format!("skill:{room}/{skill}");
            (
                key,
                "home/skill".into(),
                card.title.clone(),
                card.body.clone(),
            )
        }));
    }
    let mut added = 0;
    for (key, path, title, body) in &rows {
        if !transaction.query_row(sql::KEY_EXISTS, [key], |row| row.get(0))? {
            let kind = Kind::Setting { key };
            put(
                &transaction,
                &Entry {
                    room: "cotx",
                    kind,
                    path,
                    title,
                    body,
                },
            )?;
            added += 1;
        }
        if key.starts_with("room:") {
            let folder: String =
                transaction.query_row(sql::NEWEST_OF_KEY, [key], |row| row.get(4))?;
            fs::create_dir_all(home.join(&folder)).map_err(lost)?;
            folders.push(folder);
        }
    }
    transaction.commit()?;
    Ok(format!(
        "{name}: added {added} rows, {} skills in the index",
        wanted.len()
    ))
}

fn wanted_settings(file: &Path) -> Result<(String, String)> {
    let lost = |cause: Io| Error::Refused(format!("settings not read: {cause}"));
    let deny = file
        .with_file_name("praxis")
        .join("departments/core/deny.json");
    let deny = match fs::read_to_string(deny) {
        Ok(text) => text,
        Err(cause) if cause.kind() == ErrorKind::NotFound => "[]".into(),
        Err(cause) => return Err(lost(cause)),
    };
    let program = std::env::current_exe().map_err(lost)?;
    let shelf = file
        .with_file_name("skills")
        .to_string_lossy()
        .replace('\\', "/")
        .replacen(':', "", 1);
    let text = Connection::open_in_memory()?.query_row(
        sql::SETTINGS,
        params![program.to_string_lossy(), deny, shelf],
        |row| row.get(0),
    )?;
    Ok((text, deny))
}

fn settings(room: &Path, text: &str) -> Result<Option<String>> {
    let folder = room.join(".claude");
    let path = folder.join("settings.json");
    if path.exists() {
        let same = fs::read_to_string(&path).is_ok_and(|found| found == text);
        let line = format!("{} is there; left as it is: cotx hooks", path.display());
        return Ok((!same).then_some(line));
    }
    fs::create_dir_all(folder)
        .and_then(|()| fs::write(path, text))
        .map_err(|cause| Error::Refused(format!("settings not written: {cause}")))?;
    Ok(None)
}

const HOOKS: [(&str, &str); 2] = [("SessionStart", "start"), ("UserPromptSubmit", "say")];

fn gap(memory: &Connection, path: &Path) -> Result<Option<String>> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(cause) if cause.kind() == ErrorKind::NotFound => {
            return Ok(Some("no settings file".into()));
        }
        Err(cause) => return Ok(Some(format!("not read: {cause}"))),
    };
    let text = text.trim_start_matches('\u{feff}');
    if !memory.query_row("SELECT json_valid(?1)", [text], |row| row.get(0))? {
        return Ok(Some(
            "settings.json is not valid JSON; mend it by hand".into(),
        ));
    }
    if !memory.query_row(sql::SHAPE, [text], |row| row.get(0))? {
        return Ok(Some(
            "settings.json has permissions or hooks in an unknown shape; mend it by hand".into(),
        ));
    }
    let mut missing = Vec::new();
    for (event, word) in HOOKS {
        if !memory.query_row(sql::HAS_HOOK, [text, event, word], |row| row.get(0))? {
            missing.push(event);
        }
    }
    if memory.query_row(sql::HOOKS_OFF, [text], |row| row.get(0))? {
        return Ok(Some("disableAllHooks is on".into()));
    }
    Ok((!missing.is_empty()).then(|| format!("missing {}", missing.join(" and "))))
}

fn gaps(ledger: &Connection) -> Result<Vec<(String, String)>> {
    let file = ledger.path().unwrap_or_default().to_string();
    let Some(home) = Path::new(&file).parent().and_then(Path::parent) else {
        return Ok(Vec::new());
    };
    let memory = Connection::open_in_memory()?;
    let folders = ledger
        .prepare(sql::ROOM_FOLDERS)?
        .query_map([], |row| row.get(0))?
        .collect::<rusqlite::Result<Vec<String>>>()?;
    let mut found = Vec::new();
    for folder in folders {
        let room = home.join(&folder);
        if room.is_dir()
            && let Some(why) = gap(&memory, &room.join(".claude/settings.json"))?
        {
            found.push((folder, why));
        }
    }
    Ok(found)
}

const LEFT: &str = "hooks:left";

fn left(ledger: &Connection) -> Result<String> {
    Ok(ledger
        .query_row(sql::NEWEST_OF_KEY, [LEFT], |row| row.get(6))
        .optional()?
        .unwrap_or_default())
}

fn keep_left(ledger: &Connection, title: &str, body: &str) -> Result<()> {
    if left(ledger)? != body {
        put(
            ledger,
            &Entry {
                room: "cotx",
                kind: Kind::Setting { key: LEFT },
                path: "home/hooks",
                title,
                body,
            },
        )?;
    }
    Ok(())
}

pub(crate) fn new_gaps(ledger: &Connection) -> Result<Vec<String>> {
    let known = left(ledger)?;
    Ok(gaps(ledger)?
        .into_iter()
        .filter(|(folder, why)| !known.lines().any(|line| line == format!("{folder}: {why}")))
        .map(|(folder, _)| folder)
        .collect())
}

pub fn hooks(file: &Path, restore: bool, leave: bool) -> Result<String> {
    let lost = |cause: Io| Error::Refused(format!("hooks stopped: {cause}"));
    let file = std::path::absolute(file).map_err(lost)?;
    let ledger = open(&file)?;
    let home = file.parent().and_then(Path::parent).unwrap_or(&file);
    let found = gaps(&ledger)?;
    if found.is_empty() {
        return Ok("every room has its two hooks".into());
    }
    if !restore {
        let mut lines: Vec<String> = found
            .iter()
            .map(|(folder, why)| format!("{folder}: {why}"))
            .collect();
        let now = lines.join("\n");
        if leave {
            keep_left(&ledger, "The owner leaves these hooks as they are", &now)?;
            lines.push("left as they are; the card is quiet until something else changes".into());
        } else if left(&ledger)? == now {
            lines.push("the owner chose to leave these; do not ask again".into());
        } else {
            lines.push("put them back, other hooks stay: cotx hooks --restore".into());
            lines.push("the owner says no: cotx hooks --leave".into());
        }
        return Ok(lines.join("\n"));
    }
    keep_left(&ledger, "Hooks were put back", "")?;
    let (ours, deny) = wanted_settings(&file)?;
    let memory = Connection::open_in_memory()?;
    let mut lines = Vec::new();
    for (folder, why) in found {
        let path = home.join(&folder).join(".claude/settings.json");
        if !path.exists() {
            settings(&home.join(&folder), &ours)?;
            lines.push(format!("{folder}: settings written"));
            continue;
        }
        if !why.starts_with("missing") {
            lines.push(format!("{folder}: {why}; not touched"));
            continue;
        }
        let old = fs::read_to_string(&path).map_err(lost)?;
        let mut text = old.trim_start_matches('\u{feff}').to_string();
        let added: i64 = memory.query_row(sql::DENY_GONE, [&text, &deny], |row| row.get(0))?;
        for (event, word) in HOOKS {
            if !memory.query_row(sql::HAS_HOOK, [&text, event, word], |row| row.get(0))? {
                let place = format!("$.hooks.{event}");
                text =
                    memory.query_row(sql::JOIN_LIST, [&text, &ours, &place], |row| row.get(0))?;
            }
        }
        for list in ["$.permissions.allow", "$.permissions.deny"] {
            text = memory.query_row(sql::JOIN_LIST, [&text, &ours, list], |row| row.get(0))?;
        }
        fs::write(path.with_file_name("settings.before-cotx.json"), old).map_err(lost)?;
        fs::write(&path, text).map_err(lost)?;
        let mut line =
            format!("{folder}: hooks are back; the old file is settings.before-cotx.json");
        if added > 0 {
            line.push_str(&format!("; {added} secret-file deny lines added"));
        }
        lines.push(line);
    }
    lines.push("start a new chat in these rooms".into());
    Ok(lines.join("\n"))
}
