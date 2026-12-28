use std::collections::BTreeSet;
use std::fs;
use std::io::{Error as Io, ErrorKind};
use std::path::{Path, PathBuf};

use rusqlite::{Connection, TransactionBehavior, params};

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
    let program = std::env::current_exe().map_err(lost)?;
    let deny = match fs::read_to_string(departments.join("core").join("deny.json")) {
        Ok(text) => text,
        Err(cause) if cause.kind() == ErrorKind::NotFound => "[]".into(),
        Err(cause) => return Err(lost(cause)),
    };
    for folder in &folders {
        report.extend(settings(&home.join(folder), &program, &deny)?);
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
    let rows = transaction
        .prepare(sql::DEPARTMENT_ROWS)?
        .query_map(values, |row| row.try_into())?
        .collect::<rusqlite::Result<Vec<(String, String, String, String)>>>()?;
    let (mut added, mut copied) = (0, 0);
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
    let shelf = home.join(".claude").join("skills");
    let wanted = transaction
        .prepare(sql::ITEMS)?
        .query_map(
            [read("skill.json")?.unwrap_or_else(|| "[]".into())],
            |row| row.get(0),
        )?
        .collect::<rusqlite::Result<Vec<String>>>()?;
    for skill in wanted {
        let target = shelf.join(&skill);
        if target.exists() {
            continue;
        }
        let source = file.with_file_name("skills").join(&skill);
        let mut queue = vec![PathBuf::new()];
        while let Some(inner) = queue.pop() {
            let items = fs::read_dir(source.join(&inner)).map_err(lost)?;
            fs::create_dir_all(target.join(&inner)).map_err(lost)?;
            for item in items {
                let item = item.map_err(lost)?;
                let path = inner.join(item.file_name());
                if item.path().is_dir() {
                    queue.push(path);
                } else {
                    fs::copy(item.path(), target.join(path)).map_err(lost)?;
                }
            }
        }
        copied += 1;
    }
    transaction.commit()?;
    Ok(format!("{name}: added {added} rows and {copied} skills"))
}

fn settings(room: &Path, program: &Path, deny: &str) -> Result<Option<String>> {
    let folder = room.join(".claude");
    let path = folder.join("settings.json");
    let text: String = Connection::open_in_memory()?.query_row(
        sql::SETTINGS,
        params![program.to_string_lossy(), deny],
        |row| row.get(0),
    )?;
    if path.exists() {
        let same = fs::read_to_string(&path).is_ok_and(|found| found == text);
        let line = format!(
            "{} is there; add the two hooks by hand, see README",
            path.display()
        );
        return Ok((!same).then_some(line));
    }
    fs::create_dir_all(folder)
        .and_then(|()| fs::write(path, text))
        .map_err(|cause| Error::Refused(format!("settings not written: {cause}")))?;
    Ok(None)
}
