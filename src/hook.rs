use std::fs;
use std::io::{Write, read_to_string, stderr, stdin};
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::read::start_card;
use crate::{Error, Note, Page, Result, TITLE_LIMIT, log, mask, open, refuse, sql};
use rusqlite::{Connection, OptionalExtension, params};

const CARD_BUDGET: usize = 9_900;
const STALE: Duration = Duration::from_secs(3600);

pub fn hook(event: &str, ledger: &Path) -> String {
    let done = (|| {
        let input = read_to_string(stdin()).map_err(|cause| Error::Refused(cause.to_string()))?;
        let set = std::env::var("CLAUDE_PROJECT_DIR").unwrap_or_default();
        let (folder, session, words, now): (String, Option<String>, Option<String>, String) =
            Connection::open_in_memory()?
                .query_row(sql::EVENT, [input, set], |row| row.try_into())?;
        match (event, session, words) {
            ("start", Some(session), _) => start(ledger, &folder, &session),
            ("say", _, Some(words)) => say(ledger, &folder, &words, "")
                .or_else(|cause| park(ledger, &folder, &now, &words).and(Err(cause)))
                .map(|()| String::new()),
            _ => refuse("the hook is start or say, with session_id or prompt in its input"),
        }
    })();
    done.unwrap_or_else(|cause: Error| {
        let line = cause.to_string().replace(char::is_control, " ");
        let _ = writeln!(stderr(), "{line}");
        String::new()
    })
}

fn room_here(ledger: &Connection, file: &Path, folder: &str) -> Result<Option<(String, String)>> {
    let file = std::path::absolute(file).map_err(|cause| Error::Refused(cause.to_string()))?;
    let home = file.parent().and_then(Path::parent).unwrap_or(&file);
    let values = params![home.to_string_lossy(), folder, cfg!(windows)];
    let room = ledger.query_row(sql::ROOM_AT, values, |row| row.try_into());
    Ok(room.optional()?)
}

fn start(file: &Path, folder: &str, session: &str) -> Result<String> {
    let ledger = open(file)?;
    let Some((room, _)) = room_here(&ledger, file, folder)? else {
        return Ok(String::new());
    };
    let waiting = fs::read_dir(file.with_file_name("waiting")).into_iter();
    let found = waiting.flatten().filter_map(|item| Some(item.ok()?.path()));
    let (mut parked, drafts): (Vec<PathBuf>, Vec<PathBuf>) =
        found.partition(|path| path.extension().is_none());
    for draft in drafts.iter().filter(|path| stale(path)) {
        let _ = fs::remove_file(draft);
    }
    parked.sort();
    let put_back = parked.into_iter().try_for_each(|path| {
        let text = fs::read_to_string(&path).unwrap_or_default();
        if let [folder, at, words] = text.splitn(3, '\n').collect::<Vec<_>>()[..] {
            say(file, folder, words, &format!("\n(said {at})"))?;
            let _ = fs::remove_file(path);
        }
        Ok(())
    });
    let card = start_card(&ledger, &room, CARD_BUDGET)?;
    let kept = keep_room(file, session, &room);
    for done in [put_back, kept, crate::store::backup(&ledger, file)] {
        if let Err(cause) = done {
            let _ = writeln!(stderr(), "{cause}");
        }
    }
    Ok(card)
}

fn stale(path: &Path) -> bool {
    let age = fs::metadata(path).and_then(|found| found.modified());
    path.extension().is_some_and(|end| end == "tmp")
        && age.is_ok_and(|at| at.elapsed().is_ok_and(|age| age > STALE))
}

fn say(file: &Path, folder: &str, words: &str, when: &str) -> Result<()> {
    let words = mask(words)?;
    if words.trim().is_empty() || words.starts_with("<task-notification>") {
        return Ok(());
    }
    let mut ledger = open(file)?;
    let Some((room, path)) = room_here(&ledger, file, folder)? else {
        return Ok(());
    };
    let title: String = words.trim().chars().take(TITLE_LIMIT).collect();
    let page = Page {
        room: &room,
        path: &path,
        title: &title,
        body: &(words + when),
    };
    log(&mut ledger, Note::Said, &page).map(|_| ())
}

fn park(file: &Path, folder: &str, at: &str, words: &str) -> Result<()> {
    let text = format!("{folder}\n{at}\n{}", mask(words)?);
    let waiting = file.with_file_name("waiting");
    let path = waiting.join(format!(
        "{}-{}",
        at.replace([':', '.'], ""),
        std::process::id()
    ));
    let draft = path.with_extension("tmp");
    let _ = fs::create_dir(waiting);
    fs::write(&draft, text)
        .and_then(|()| fs::rename(&draft, &path))
        .map_err(|cause| Error::Refused(format!("the words could not be kept: {cause}")))
}

fn chat(file: &Path, session: &str) -> Option<PathBuf> {
    let plain = |letter: char| letter.is_ascii_alphanumeric() || letter == '-';
    let named = !session.is_empty() && session.chars().all(plain);
    named.then(|| file.with_file_name("chats").join(session))
}

fn keep_room(file: &Path, session: &str, room: &str) -> Result<()> {
    let Some(path) = chat(file, session) else {
        return Ok(());
    };
    fs::create_dir_all(file.with_file_name("chats"))
        .and_then(|()| fs::write(path, room))
        .map_err(|cause| Error::Refused(format!("the chat's room is not kept: {cause}")))
}

pub fn room_of(file: &Path, session: &str) -> Option<String> {
    fs::read_to_string(chat(file, session)?).ok()
}
