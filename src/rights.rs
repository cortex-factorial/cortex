use rusqlite::Connection;

use crate::{Page, Result, mask, refuse, sql};

struct RoomCard {
    id: String,
    folder: String,
    kind: String,
    parent: String,
}

fn field(body: &str, name: &str) -> String {
    let found = body.lines().find_map(|line| line.strip_prefix(name));
    found.unwrap_or_default().to_string()
}

fn cards(ledger: &Connection) -> Result<Vec<RoomCard>> {
    let mut rows = ledger.prepare(sql::ROOM_CARDS)?;
    let found = rows.query_map([], |row| {
        let body: String = row.get(2)?;
        Ok(RoomCard {
            id: row.get(0)?,
            folder: row.get(1)?,
            kind: field(&body, "kind: "),
            parent: field(&body, "parent: "),
        })
    })?;
    Ok(found.collect::<rusqlite::Result<Vec<_>>>()?)
}

fn of_kind<'a>(rooms: &'a [RoomCard], kind: &str) -> Vec<&'a str> {
    let found = rooms.iter().filter(|room| room.kind == kind);
    found.map(|room| room.id.as_str()).collect()
}

fn keepers<'a>(rooms: &'a [RoomCard], owner: &RoomCard) -> Vec<&'a str> {
    let above = if owner.kind == "orchestrator" {
        "assistant"
    } else {
        "orchestrator"
    };
    of_kind(rooms, above)
}

fn lead_of_shared<'a>(
    ledger: &Connection,
    rooms: &'a [RoomCard],
    owner: &RoomCard,
    name: &str,
) -> Result<Option<&'a str>> {
    let Some(lead) = rooms
        .iter()
        .find(|room| room.id == owner.parent && room.kind == "[HQ]")
    else {
        return Ok(None);
    };
    let department = rooms
        .iter()
        .filter(|room| room.id == lead.id || room.parent == lead.id);
    let mut holders = 0;
    for room in department {
        let key = format!("rule:{}/{name}", room.id);
        let held: bool =
            ledger.query_row(sql::WRITTEN_BY_ANOTHER, [&key, &lead.id], |row| row.get(0))?;
        holders += usize::from(held);
    }
    Ok((holders > 1).then_some(lead.id.as_str()))
}

fn demand(allowed: &[&str], room: &str, act: &str) -> Result<()> {
    if allowed.contains(&room) {
        return Ok(());
    }
    let mut names: Vec<&str> = Vec::new();
    for name in allowed {
        if !names.contains(name) {
            names.push(name);
        }
    }
    let Some(last) = names.pop() else {
        return refuse(format!("no room may {act}"));
    };
    let who = if names.is_empty() {
        last.to_string()
    } else {
        format!("{} or {last}", names.join(", "))
    };
    refuse(format!("only {who} may {act}, not {room}"))
}

pub(crate) fn require_rights(ledger: &Connection, act: &str, key: &str, page: &Page) -> Result<()> {
    let rooms = cards(ledger)?;
    let find = |id: &str| rooms.iter().find(|room| room.id == id);
    let chiefs = of_kind(&rooms, "orchestrator");
    let room = page.room;
    let set = format!("{act} {key}");
    let Some((sort, name)) = key.split_once(':') else {
        return demand(&chiefs, room, &set);
    };
    if sort == "room" {
        let Some(target) = find(name) else {
            return demand(&chiefs, room, &set);
        };
        let mut allowed = vec![target.id.as_str()];
        allowed.extend(keepers(&rooms, target));
        allowed.extend(chiefs.iter().filter(|_| target.kind != "orchestrator"));
        demand(&allowed, room, &set)?;
        if field(page.body, "kind: ") != target.kind
            || field(page.body, "parent: ") != target.parent
        {
            let others: Vec<&str> = chiefs
                .iter()
                .copied()
                .filter(|id| *id != target.id)
                .collect();
            demand(
                &others,
                room,
                &format!("change the kind or parent of {key}"),
            )?;
        }
        if room == target.id && mask(page.path)? != target.folder {
            let above: Vec<&str> = keepers(&rooms, target)
                .into_iter()
                .filter(|id| *id != target.id)
                .collect();
            demand(&above, room, &format!("change the folder of {key}"))?;
        }
        return Ok(());
    }
    let Some((owner, name)) = name
        .split_once('/')
        .and_then(|(owner, name)| Some((find(owner)?, name)))
    else {
        return demand(&chiefs, room, &set);
    };
    if sort == "rule" && name == "permission" {
        return demand(&keepers(&rooms, owner), room, &set);
    }
    let mut allowed = vec![owner.id.as_str()];
    allowed.extend(&chiefs);
    if sort == "rule" {
        allowed.extend(lead_of_shared(ledger, &rooms, owner, name)?);
    }
    demand(&allowed, room, &set)
}
