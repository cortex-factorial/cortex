mod body;
mod hook;
mod install;
mod mask;
mod moves;
mod read;
mod rights;
mod skill;
mod sql;
mod store;

use std::fmt;

use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

pub use body::body;
pub use hook::{hook, room_of};
pub use install::{hooks, init};
pub use mask::mask;
pub use moves::{Move, Rule, State, Who};
pub use read::{Filter, find, get, ls, me};
pub use skill::skills;
pub use store::{create, open};

pub const TITLE_LIMIT: usize = 200;
pub(crate) const RETIRE: &str = "retire";
const KEY_TYPES: [&str; 4] = ["room:", "rule:", "flow:", "skill:"];

#[derive(Debug)]
pub enum Error {
    Refused(String),
    Database(rusqlite::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Refused(reason) => write!(out, "refused: {reason}"),
            Error::Database(cause) => write!(out, "ledger database failed: {cause}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<rusqlite::Error> for Error {
    fn from(cause: rusqlite::Error) -> Self {
        Error::Database(cause)
    }
}

pub type Result<T> = std::result::Result<T, Error>;

pub fn refuse<T>(reason: impl Into<String>) -> Result<T> {
    Err(Error::Refused(reason.into()))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Note {
    Decision,
    Fact,
    Incident,
    Said,
}

impl Note {
    pub fn word(self) -> &'static str {
        match self {
            Note::Decision => "decision",
            Note::Fact => "fact",
            Note::Incident => "incident",
            Note::Said => "said",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Kind<'a> {
    Setting { key: &'a str },
    Retire { key: &'a str },
    Note(Note),
    Issue { receiver: &'a str, uat: &'a str },
    Step { step: Move, ticket: i64 },
}

#[derive(Debug, Clone, Copy)]
pub struct Entry<'a> {
    pub room: &'a str,
    pub kind: Kind<'a>,
    pub path: &'a str,
    pub title: &'a str,
    pub body: &'a str,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Draft<'a> {
    pub issuer: &'a str,
    pub receiver: &'a str,
    pub path: &'a str,
    pub title: &'a str,
    pub uat: &'a str,
    pub body: &'a str,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Page<'a> {
    pub room: &'a str,
    pub path: &'a str,
    pub title: &'a str,
    pub body: &'a str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Issued {
    New(i64),
    Already(i64),
}

pub(crate) struct Row {
    pub id: i64,
    pub at: String,
    pub room: String,
    pub kind: String,
    pub path: String,
    pub title: String,
    pub body: String,
    pub receiver: Option<String>,
    pub ticket: Option<i64>,
    pub key: Option<String>,
    pub uat: Option<String>,
}

impl Row {
    pub(crate) fn from(row: &rusqlite::Row) -> rusqlite::Result<Row> {
        Ok(Row {
            id: row.get(0)?,
            at: row.get(1)?,
            room: row.get(2)?,
            kind: row.get(3)?,
            path: row.get(4)?,
            title: row.get(5)?,
            body: row.get(6)?,
            receiver: row.get(7)?,
            ticket: row.get(8)?,
            key: row.get(9)?,
            uat: row.get(10)?,
        })
    }
}

#[derive(Debug)]
pub struct Ticket {
    pub id: i64,
    pub issuer: String,
    pub receiver: String,
    pub path: String,
    pub title: String,
    pub body: String,
    pub uat: String,
    pub state: State,
}

pub fn put(ledger: &Connection, entry: &Entry) -> Result<i64> {
    let (kind, receiver, ticket, key, uat) = match entry.kind {
        Kind::Setting { key } => ("set", None, None, Some(key), None),
        Kind::Retire { key } => (RETIRE, None, None, Some(key), None),
        Kind::Note(note) => (note.word(), None, None, None, None),
        Kind::Issue { receiver, uat } => ("issue", Some(receiver), None, None, Some(uat)),
        Kind::Step { step, ticket } => (step.rule().word, None, Some(ticket), None, None),
    };
    ledger.execute(
        sql::INSERT,
        params![
            entry.room,
            kind,
            mask(entry.path)?,
            mask(entry.title)?,
            mask(entry.body)?,
            receiver,
            ticket,
            key,
            uat.map(mask).transpose()?
        ],
    )?;
    Ok(ledger.last_insert_rowid())
}

pub(crate) fn row(ledger: &Connection, id: i64) -> Result<Option<Row>> {
    Ok(ledger.query_row(sql::ROW, [id], Row::from).optional()?)
}

pub fn ticket(ledger: &Connection, id: i64) -> Result<Ticket> {
    let Some(row) = row(ledger, id)? else {
        return refuse(format!("no ticket {id}; give the id that issue printed"));
    };
    let (Some(receiver), Some(uat)) = (row.receiver, row.uat) else {
        return refuse(format!(
            "row {id} is not a ticket; give the id that issue printed"
        ));
    };
    Ok(Ticket {
        id,
        issuer: row.room,
        receiver,
        path: row.path,
        title: row.title,
        body: row.body,
        uat,
        state: state_of(ledger, id)?,
    })
}

fn state_of(ledger: &Connection, id: i64) -> Result<State> {
    let newest = ledger
        .query_row(sql::NEWEST_STEP, [id], |row| row.get::<_, String>(0))
        .optional()?;
    newest.map_or(Ok(State::Issued), |word| state_after(id, &word))
}

pub(crate) fn state_after(id: i64, word: &str) -> Result<State> {
    match Move::named(word) {
        Some(step) => Ok(step.rule().to),
        None => refuse(format!(
            "ticket {id} has a step \"{word}\" unknown to this program; use a newer cotx"
        )),
    }
}

fn blank(text: &str) -> bool {
    text.trim().is_empty()
}

fn require_filled(fields: &[(&str, &str)]) -> Result<()> {
    let missing: Vec<&str> = fields
        .iter()
        .filter(|(_, value)| blank(value))
        .map(|(name, _)| *name)
        .collect();
    if missing.is_empty() {
        Ok(())
    } else {
        refuse(format!(
            "missing or blank: {}; give each a value",
            missing.join(", ")
        ))
    }
}

fn require_shape(path: &str, title: &str) -> Result<()> {
    let length = title.chars().count();
    if length > TITLE_LIMIT {
        return refuse(format!(
            "--title has {length} characters; use at most {TITLE_LIMIT}"
        ));
    }
    if path
        .split('/')
        .any(|part| part.is_empty() || part != part.trim())
    {
        return refuse(format!(
            "--in {path} has an empty or space-edged part; write project/topic"
        ));
    }
    Ok(())
}

pub(crate) fn require_room(ledger: &Connection, room: &str) -> Result<()> {
    let key = format!("room:{room}");
    if ledger.query_row(sql::KEY_EXISTS, [key], |row| row.get(0))? {
        Ok(())
    } else {
        refuse(format!("no room {room}; name a room that exists"))
    }
}

pub fn issue(ledger: &mut Connection, draft: &Draft) -> Result<Issued> {
    require_filled(&[
        ("--as", draft.issuer),
        ("--to", draft.receiver),
        ("--in", draft.path),
        ("--title", draft.title),
        ("--uat", draft.uat),
    ])?;
    require_shape(draft.path, draft.title)?;
    let transaction = ledger.transaction_with_behavior(TransactionBehavior::Immediate)?;
    require_room(&transaction, draft.issuer)?;
    require_room(&transaction, draft.receiver)?;
    if draft.issuer == draft.receiver {
        return refuse(format!(
            "--to is the issuer {}; name another room",
            draft.issuer
        ));
    }
    let same = transaction
        .query_row(
            sql::SAME_TICKET,
            params![
                draft.issuer,
                draft.receiver,
                mask(draft.path)?,
                mask(draft.title)?,
                mask(draft.uat)?,
                mask(draft.body)?
            ],
            |row| row.get(0),
        )
        .optional()?;
    if let Some(id) = same {
        return Ok(Issued::Already(id));
    }
    let id = put(
        &transaction,
        &Entry {
            room: draft.issuer,
            kind: Kind::Issue {
                receiver: draft.receiver,
                uat: draft.uat,
            },
            path: draft.path,
            title: draft.title,
            body: draft.body,
        },
    )?;
    transaction.commit()?;
    Ok(Issued::New(id))
}

pub fn step(ledger: &mut Connection, step: Move, id: i64, room: &str, saw: &str) -> Result<i64> {
    require_filled(&[("--as", room)])?;
    let rule = step.rule();
    let transaction = ledger.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let ticket = ticket(&transaction, id)?;
    if !rule.from.contains(&ticket.state) {
        let from: Vec<&str> = rule.from.iter().map(|state| state.word()).collect();
        return refuse(format!(
            "ticket {id} is {}; {} needs it {}",
            ticket.state.word(),
            rule.word,
            from.join(" or ")
        ));
    }
    let allowed = match rule.who {
        Who::Issuer => &ticket.issuer,
        Who::Receiver => &ticket.receiver,
    };
    if room != allowed {
        return refuse(format!(
            "only {allowed} may {} ticket {id}, not {room}",
            rule.word
        ));
    }
    if rule.needs_saw && blank(saw) {
        return refuse(format!(
            "missing or blank: --saw; {} needs what was seen, asked or why",
            rule.word
        ));
    }
    let row = put(
        &transaction,
        &Entry {
            room,
            kind: Kind::Step { step, ticket: id },
            path: &ticket.path,
            title: "",
            body: saw,
        },
    )?;
    transaction.commit()?;
    Ok(row)
}

pub fn log(ledger: &mut Connection, note: Note, page: &Page) -> Result<i64> {
    record(ledger, Kind::Note(note), page)
}

fn require_key(key: &str) -> Result<()> {
    let named = KEY_TYPES
        .iter()
        .any(|kind| key.strip_prefix(kind).is_some_and(|name| !name.is_empty()));
    if !named || key.contains(|letter: char| letter.is_whitespace() || letter.is_control()) {
        return refuse(format!(
            "key {key} is not one; write room:, rule:, flow: or skill: and a name without spaces"
        ));
    }
    if mask(key)? != key {
        return refuse("the key looks like a secret; name it something else");
    }
    Ok(())
}

pub fn set(ledger: &mut Connection, key: &str, page: &Page) -> Result<i64> {
    require_key(key)?;
    record(ledger, Kind::Setting { key }, page)
}

pub fn retire(ledger: &mut Connection, key: &str, room: &str, why: &str) -> Result<i64> {
    require_filled(&[("--as", room), ("--why", why)])?;
    require_key(key)?;
    if key.starts_with("room:") || (key.starts_with("rule:") && key.ends_with("/permission")) {
        return refuse(format!(
            "{key} cannot be retired; room cards and permission rules stay"
        ));
    }
    let transaction = ledger.transaction_with_behavior(TransactionBehavior::Immediate)?;
    require_room(&transaction, room)?;
    let page = Page {
        room,
        body: why,
        ..Page::default()
    };
    rights::require_rights(&transaction, "retire", key, &page)?;
    let Some(old) = transaction
        .query_row(sql::NEWEST_OF_KEY, [key], Row::from)
        .optional()?
    else {
        return refuse(format!("no key {key}; name a key that exists"));
    };
    if old.kind == RETIRE {
        return refuse(format!("{key} is already retired"));
    }
    let id = put(
        &transaction,
        &Entry {
            room,
            kind: Kind::Retire { key },
            path: &old.path,
            title: "",
            body: why,
        },
    )?;
    transaction.commit()?;
    Ok(id)
}

fn record(ledger: &mut Connection, kind: Kind, page: &Page) -> Result<i64> {
    require_filled(&[
        ("--as", page.room),
        ("--in", page.path),
        ("--title", page.title),
    ])?;
    require_shape(page.path, page.title)?;
    let transaction = ledger.transaction_with_behavior(TransactionBehavior::Immediate)?;
    require_room(&transaction, page.room)?;
    if let Kind::Setting { key } = kind {
        rights::require_rights(&transaction, "set", key, page)?;
    }
    let id = put(
        &transaction,
        &Entry {
            room: page.room,
            kind,
            path: page.path,
            title: page.title,
            body: page.body,
        },
    )?;
    transaction.commit()?;
    Ok(id)
}
