pub const APPLICATION_ID: u32 = 0x434F_5458;
pub const VERSION: u32 = 1;

pub fn mark() -> String {
    format!("PRAGMA application_id = {APPLICATION_ID}; PRAGMA user_version = {VERSION};")
}

pub const SCHEMA: &str = "
CREATE TABLE log (
  id INTEGER PRIMARY KEY,
  at TEXT NOT NULL,
  room TEXT NOT NULL,
  kind TEXT NOT NULL,
  path TEXT NOT NULL,
  title TEXT NOT NULL,
  body TEXT NOT NULL,
  to_room TEXT,
  of INTEGER,
  key TEXT,
  uat TEXT,
  CHECK ((kind = 'issue') = (to_room IS NOT NULL)),
  CHECK ((kind = 'issue') = (uat IS NOT NULL))
) STRICT;
CREATE INDEX log_path ON log (path, id) WHERE of IS NULL;
CREATE INDEX log_of ON log (of, id);
CREATE INDEX log_key ON log (key, id);
CREATE INDEX log_to ON log (to_room) WHERE kind = 'issue';
CREATE INDEX log_from ON log (room) WHERE kind = 'issue';
CREATE VIRTUAL TABLE word USING fts5 (
  title, body, path, uat, key, content = 'log', content_rowid = 'id', tokenize = 'trigram'
);
CREATE TRIGGER log_word AFTER INSERT ON log BEGIN
  INSERT INTO word (rowid, title, body, path, uat, key)
  VALUES (new.id, new.title, new.body, new.path, new.uat, new.key);
END;
CREATE TRIGGER log_no_update BEFORE UPDATE ON log
BEGIN SELECT RAISE(ABORT, 'the log is append only'); END;
CREATE TRIGGER log_no_delete BEFORE DELETE ON log
BEGIN SELECT RAISE(ABORT, 'the log is append only'); END;
CREATE TRIGGER log_no_replace BEFORE INSERT ON log
WHEN EXISTS (SELECT 1 FROM log WHERE id = NEW.id)
BEGIN SELECT RAISE(ABORT, 'the log is append only'); END;
";

pub const INSERT: &str = "
INSERT INTO log (at, room, kind, path, title, body, to_room, of, key, uat)
VALUES (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
";

macro_rules! rows {
    ($($tail:expr),+) => {
        concat!(
            "SELECT id, at, room, kind, path, title, body, to_room, of, key, uat FROM log ",
            $($tail),+
        )
    };
}

macro_rules! newest {
    () => {
        "id = (SELECT max(id) FROM log AS last WHERE last.key = log.key)"
    };
}

macro_rules! in_use {
    () => {
        "NOT EXISTS (SELECT 1 FROM log AS gone WHERE gone.key = log.key AND gone.kind = 'retire'
           AND gone.id = (SELECT max(id) FROM log AS last WHERE last.key = gone.key))"
    };
}

pub const ROW: &str = rows!("WHERE id = ?1");
pub const STEPS: &str = rows!("WHERE of = ?1 ORDER BY id");
pub const NEWEST_OF_KEY: &str = rows!("WHERE key = ?1 ORDER BY id DESC LIMIT 1");
pub const ROWS_AT: &str = rows!(
    "WHERE of IS NULL AND kind <> 'retire' AND path = ?1
     AND (?5 = '' OR kind = ?5) AND (?6 = '' OR room = ?6) AND (?4 OR key IS NULL OR ",
    newest!(),
    ") ORDER BY id DESC LIMIT ?2 OFFSET ?3"
);

pub const NEWEST_STEP: &str = "SELECT kind FROM log WHERE of = ?1 ORDER BY id DESC LIMIT 1";

pub const KEY_EXISTS: &str = "SELECT EXISTS (SELECT 1 FROM log WHERE key = ?1)";

pub const ROOM_CARDS: &str = "
SELECT substr(key, 6), path, body FROM log
WHERE id IN (SELECT max(id) FROM log WHERE key >= 'room:' AND key < 'room;' GROUP BY key)
ORDER BY key
";

pub const WRITTEN_BY_ANOTHER: &str =
    "SELECT EXISTS (SELECT 1 FROM log WHERE key = ?1 AND room <> ?2)";

pub const SAME_TICKET: &str = "
SELECT id FROM log AS ticket
WHERE kind = 'issue' AND room = ?1 AND to_room = ?2 AND path = ?3 AND title = ?4
  AND uat = ?5 AND body = ?6 AND NOT EXISTS (SELECT 1 FROM log WHERE of = ticket.id)
ORDER BY id LIMIT 1
";

pub const OLDER_OF_KEY: &str = "SELECT count(*), max(id) FROM log WHERE key = ?1 AND id < ?2";

pub const NEWER_OF_KEY: &str = "SELECT max(id) FROM log WHERE key = ?1 AND id > ?2";

pub const SAID_AFTER: &str = "
SELECT count(*) FROM log
WHERE kind = 'said' AND id > ?1 AND id < (SELECT max(id) FROM log WHERE kind = 'said')
";

pub const BRANCHES: &str = concat!(
    "SELECT substr(rest, 1, instr(rest || '/', '/') - 1) AS part, count(*)
     FROM (SELECT substr(path, ?1) AS rest FROM log
       WHERE of IS NULL AND kind <> 'retire' AND path >= ?2 AND path < ?3
       AND (?5 = '' OR kind = ?5) AND (?6 = '' OR room = ?6) AND (?4 OR key IS NULL OR ",
    newest!(),
    ")) GROUP BY part ORDER BY part"
);

pub const KEYS_UNDER: &str = concat!(
    "SELECT count(DISTINCT key) FROM log WHERE key >= ?1 AND key < ?2 AND ",
    in_use!()
);

pub const KEYS_FOR_ROOM: &str = concat!(
    "SELECT key, title, body, max(id) FROM log
     WHERE key >= ?1 AND key < ?2 AND (instr(key, '/') = 0 OR substr(key, 1, ?4) = ?3) AND ",
    in_use!(),
    " GROUP BY key ORDER BY key"
);

pub const SETTLED: &str = "
SELECT id, title, count(*) OVER () FROM log
WHERE of IS NULL AND key IS NULL AND kind IN ('decision', 'fact', 'incident')
  AND title NOT LIKE 'asked:%'
ORDER BY kind <> 'decision', id DESC LIMIT ?1
";

pub const TICKETS_OF_ROOM: &str = "
WITH mine AS (
  SELECT id FROM log WHERE kind = 'issue' AND to_room = ?1
  UNION ALL
  SELECT id FROM log WHERE kind = 'issue' AND room = ?1
)
SELECT ticket.id, ticket.title, ticket.room, ticket.to_room, step.kind
FROM mine
JOIN log AS ticket ON ticket.id = mine.id
LEFT JOIN log AS step ON step.id = (SELECT max(id) FROM log WHERE of = ticket.id)
ORDER BY coalesce(step.id, ticket.id)
";

pub const ASKED_ELSEWHERE: &str = "
SELECT ticket.id, ticket.to_room, step.body
FROM log AS step
JOIN log AS ticket ON ticket.id = step.of
WHERE step.kind = 'wait' AND ticket.to_room <> ?1
  AND step.id = (SELECT max(id) FROM log WHERE of = ticket.id)
ORDER BY step.id
";

pub const EVENT: &str = "
SELECT coalesce(nullif(?2, ''), json_extract(?1, '$.cwd')), json_extract(?1, '$.session_id'),
  iif(json_extract(?1, '$.agent_id') IS NULL, json_extract(?1, '$.prompt'), ''),
  strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
";

pub const ROOM_AT: &str = r"
WITH room AS (
  SELECT id, substr(key, 6) AS name, path,
    rtrim(replace(?1, '\', '/'), '/') || '/' || rtrim(replace(path, '\', '/'), '/') || '/' AS place
  FROM log
  WHERE id IN (SELECT max(id) FROM log WHERE key >= 'room:' AND key < 'room;' GROUP BY key)
), chat AS (SELECT rtrim(replace(?2, '\', '/'), '/') || '/' AS here)
SELECT name, path FROM room, chat
WHERE substr(iif(?3, lower(here), here), 1, length(place)) = iif(?3, lower(place), place)
ORDER BY length(place) DESC, id DESC LIMIT 1
";

pub const DEPARTMENT: &str = "
SELECT concat(?2, ': ', json_extract(?1, '$.suits'), ' (', json_array_length(?1, '$.rooms'), ' rooms)')
";

pub const PRAXIS: &str = "
SELECT concat(?2, ': ', json_extract(?1, '$.suits'), ' (',
  (SELECT group_concat(value, ', ') FROM json_each(?1, '$.departments')), ')')
";

pub const PARTS: &str = "SELECT value FROM json_each(?1, '$.departments')";

pub const DEPARTMENT_ROWS: &str = "
WITH room AS (
  SELECT value AS it, json_extract(value, '$.id') AS id FROM json_each(?1, '$.rooms')
), rule AS (
  SELECT json_extract(value, '$.topic') AS topic, json_extract(value, '$.key') AS key,
    json_extract(value, '$.room') AS room, json_extract(value, '$.project') AS project,
    substr(json_extract(value, '$.text'), 1, ?6) AS title,
    concat_ws(char(10), json_extract(value, '$.text'), json_extract(value, '$.why'),
      'for: ' || json_extract(value, '$.reader')) AS body
  FROM json_each(?2)
)
SELECT 'room:' || id, json_extract(it, '$.folder'), json_extract(it, '$.name'),
  concat_ws(char(10), 'kind: ' || json_extract(it, '$.kind'),
    'parent: ' || json_extract(it, '$.parent'), 'when: ' || json_extract(it, '$.when'),
    'needs: ' || json_extract(it, '$.needs'),
    'does: ' || (SELECT group_concat(value, '; ') FROM json_each(it, '$.does')),
    'does not: ' || (SELECT group_concat(value, '; ') FROM json_each(it, '$.does_not')))
FROM room
UNION ALL
SELECT 'rule:' || topic, 'home/rule', title, body FROM rule WHERE room IS NULL AND project IS NULL
UNION ALL
SELECT 'rule:' || coalesce(rule.room, room.id) || '/' || key, 'home/rule', title, body
FROM rule LEFT JOIN room ON rule.room IS NULL AND rule.project IS NOT NULL
WHERE coalesce(rule.room, room.id) IS NOT NULL
UNION ALL
SELECT 'flow:' || room.id || '/' || json_extract(flow.value, '$.flow'), 'home/flow',
  substr(json_extract(flow.value, '$.when'), 1, ?6),
  (SELECT group_concat(concat_ws(' | ', json_extract(value, '$.step'),
      'who: ' || json_extract(value, '$.who'), 'skill: ' || json_extract(value, '$.skill'),
      'passes: ' || json_extract(value, '$.passes'),
      'fails: ' || nullif(json_extract(value, '$.fails'), '')), char(10))
    FROM json_each(flow.value, '$.steps'))
FROM room, json_each(?3) AS flow
UNION ALL
SELECT 'rule:' || id || '/permission', 'home/rule', 'permission',
  (SELECT group_concat(line, char(10)) FROM (
    SELECT replace(substr(path, 3), '.', ' ') || ': ' || group_concat(atom, ', ') AS line
    FROM json_tree(?4) WHERE type = 'text' GROUP BY path ORDER BY min(id)))
FROM room WHERE ?4 IS NOT NULL
UNION ALL
SELECT 'rule:' || id || '/tools', 'home/rule', 'tools',
  'tools: ' || (SELECT group_concat(value, ', ') FROM json_each(?5))
FROM room WHERE ?5 IS NOT NULL
";

pub const ITEMS: &str = "SELECT value FROM json_each(?1)";

pub const SETTINGS: &str = "
SELECT json_pretty(json_object('autoMemoryEnabled', json('false'), 'permissions', json_object(
  'allow', json_array('Read(//' || ltrim(?3, '/') || '/**)'), 'deny', json(?2)), 'hooks', json_object(
  'SessionStart', json_array(json_object('hooks', json_array(json_object(
    'type', 'command', 'command', ?1, 'args', json_array('hook', 'start'))))),
  'UserPromptSubmit', json_array(json_object('hooks', json_array(json_object(
    'type', 'command', 'command', ?1, 'args', json_array('hook', 'say'))))))))
";

pub const ROOM_FOLDERS: &str = "
SELECT DISTINCT path FROM log
WHERE id IN (SELECT max(id) FROM log WHERE key >= 'room:' AND key < 'room;' GROUP BY key)
ORDER BY path
";

pub const HAS_HOOK: &str = "
SELECT EXISTS (
  SELECT 1 FROM json_each(?1, '$.hooks.' || ?2) AS part, json_each(part.value, '$.hooks') AS hook
  WHERE concat(json_extract(hook.value, '$.command'), ' ',
    (SELECT group_concat(value, ' ') FROM json_each(hook.value, '$.args')))
    LIKE '%cotx%hook ' || ?3
)
";

pub const HOOKS_OFF: &str = "SELECT coalesce(json_extract(?1, '$.disableAllHooks'), 0) = 1";

pub const JOIN_LIST: &str = "
SELECT json_pretty(json_set(?1, ?3, json((
  SELECT json_group_array(iif(type = 'text', value, json(value))) FROM (
    SELECT type, value FROM json_each(?1, ?3)
    UNION ALL
    SELECT type, value FROM json_each(?2, ?3) AS new
    WHERE NOT EXISTS (SELECT 1 FROM json_each(?1, ?3) AS old WHERE old.value = new.value)
  )))))
";

pub const SHAPE: &str = "
SELECT json_type(?1) = 'object'
  AND coalesce(json_type(?1, '$.permissions'), 'object') = 'object'
  AND coalesce(json_type(?1, '$.permissions.allow'), 'array') = 'array'
  AND coalesce(json_type(?1, '$.permissions.deny'), 'array') = 'array'
  AND coalesce(json_type(?1, '$.hooks'), 'object') = 'object'
  AND coalesce(json_type(?1, '$.hooks.SessionStart'), 'array') = 'array'
  AND coalesce(json_type(?1, '$.hooks.UserPromptSubmit'), 'array') = 'array'
";

pub const DENY_GONE: &str = "
SELECT count(*) FROM json_each(?2) AS line
WHERE line.value NOT IN (SELECT value FROM json_each(?1, '$.permissions.deny'))
";

pub const TODAY: &str = "SELECT strftime('ledger-%Y-%m-%d.db', 'now')";

pub const IS_BACKUP: &str = "SELECT ?1 GLOB 'ledger-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].db'";

pub const BACKUP: &str = "VACUUM INTO ?1";

pub fn find(with_index: bool, short_words: usize, every: bool, old: bool) -> String {
    let replaced = "(l.key IS NOT NULL AND l.id < (SELECT max(id) FROM log WHERE key = l.key))";
    let mut query = String::from(if with_index {
        "SELECT l.id, l.kind FROM word JOIN log AS l ON l.id = word.rowid WHERE word MATCH ?1"
    } else {
        "SELECT l.id, l.kind FROM log AS l WHERE ?1 = ''"
    });
    query.push_str(" AND (?2 = '' OR l.path = ?2 OR (l.path >= ?2 || '/' AND l.path < ?2 || '0'))");
    query.push_str(" AND (?3 = '' OR l.kind = ?3) AND (?4 = '' OR l.room = ?4)");
    query.push_str(" AND l.kind <> 'retire'");
    if !old {
        query.push_str(&format!(" AND NOT {replaced}"));
    }
    let held: Vec<String> = (0..short_words)
        .map(|number| {
            format!(
                "(instr(lower(concat_ws(' ', l.title, l.body, l.path, l.uat, l.key)), lower(?{})) > 0)",
                number + 5
            )
        })
        .collect();
    if every {
        for one in &held {
            query.push_str(&format!(" AND {one}"));
        }
    } else if !with_index && !held.is_empty() {
        query.push_str(&format!(" AND ({})", held.join(" OR ")));
    }
    let count = if every || held.is_empty() {
        String::from("0")
    } else {
        held.join(" + ")
    };
    let order = if with_index {
        format!("bm25(word, 10.0, 1.0, 4.0, 2.0, 4.0) * (1 + {count}), l.id DESC")
    } else if short_words == 0 {
        String::from("l.id DESC")
    } else if every {
        let titled: Vec<String> = (0..short_words)
            .map(|number| format!("(instr(lower(l.title), lower(?{})) > 0)", number + 5))
            .collect();
        format!("{} DESC, l.id DESC", titled.join(" + "))
    } else {
        format!("{count} DESC, l.id DESC")
    };
    let first = if old {
        format!("{replaced}, ")
    } else {
        String::new()
    };
    query.push_str(&format!(" ORDER BY {first}{order}"));
    query
}
