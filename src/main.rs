use std::collections::HashMap;
use std::ffi::OsString;
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

use cotx::{Draft, Error, Filter, Issued, Move, Note, Page, Result, refuse};

const HELP: &str = concat!(
    "cotx ",
    env!("CARGO_PKG_VERSION"),
    r#"
cotx init [<name> ...]
cotx skills <folder> [--name <set>]
cotx hooks [--restore|--leave]
cotx issue --as <room> --to <room> --in <path> --title T --uat U [--body B]
  or --body-file F for --body; --body - reads standard input
cotx accept <id> --as <room> [--saw S]
cotx deliver|check|reject|cancel <id> --as <room> --saw S
cotx wait <id> --as <room> --saw "<question to the owner>"
cotx log --as <room> --in <path> --kind decision|fact|incident --title T [--body B]
cotx set <key> --as <room> --in <path> --title T [--body B]
cotx retire <key> --as <room> --why W
cotx get <id|key> ... [--all]
cotx ls [path|--in <path>] [--kind K] [--room R] [--old] [--page N]
cotx find ["<words>"] [--in <path>] [--kind K] [--room R] [--old] [--page N]
cotx me --as <room>
cotx help [command]  (also -h, --help)
keys: room:<ID>  rule|flow|skill:<name> for all, :<ROOM>/<name> for one"#
);

struct Shape {
    options: &'static [&'static str],
    flags: &'static [&'static str],
    least: usize,
    most: usize,
}

struct Line {
    name: String,
    options: HashMap<String, String>,
    plain: Vec<String>,
}

impl Line {
    fn option(&self, name: &str) -> &str {
        self.options.get(name).map_or("", String::as_str)
    }

    fn first(&self) -> &str {
        self.plain.first().map_or("", String::as_str)
    }

    fn page(&self) -> Result<usize> {
        match self.options.get("--page") {
            None => Ok(1),
            Some(text) => match text.parse() {
                Ok(page) if page > 0 => Ok(page),
                _ => refuse(format!("--page {text} is not a page; give 1 or more")),
            },
        }
    }
}

fn shape(name: &str) -> Option<Shape> {
    let (options, flags, least, most): (&[&str], &[&str], _, _) = match name {
        "issue" => (
            &[
                "--as",
                "--to",
                "--in",
                "--title",
                "--uat",
                "--body",
                "--body-file",
            ],
            &[],
            0,
            0,
        ),
        "log" => (
            &["--as", "--in", "--kind", "--title", "--body", "--body-file"],
            &[],
            0,
            0,
        ),
        "set" => (
            &["--as", "--in", "--title", "--body", "--body-file"],
            &[],
            1,
            1,
        ),
        "retire" => (&["--as", "--why"], &[], 1, 1),
        "get" => (&[], &["--all"], 1, usize::MAX),
        "ls" => (&["--in", "--kind", "--room", "--page"], &["--old"], 0, 1),
        "find" => (&["--in", "--kind", "--room", "--page"], &["--old"], 0, 1),
        "me" => (&["--as"], &[], 0, 0),
        "help" => (&[], &[], 0, 1),
        "init" => (&[], &[], 0, usize::MAX),
        "skills" => (&["--name"], &[], 1, 1),
        "hooks" => (&[], &["--restore", "--leave"], 0, 0),
        _ if Move::named(name).is_some() => (&["--as", "--saw"], &[], 1, 1),
        _ => return None,
    };
    Some(Shape {
        options,
        flags,
        least,
        most,
    })
}

fn main() -> ExitCode {
    match run(std::env::args_os().skip(1).collect()) {
        Ok(done) => {
            if !done.is_empty() {
                let _ = writeln!(std::io::stdout(), "{done}");
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            let line = error.to_string().replace(char::is_control, " ");
            let _ = writeln!(std::io::stderr(), "{line}");
            ExitCode::FAILURE
        }
    }
}

fn help(name: &str) -> Result<String> {
    if name.is_empty() {
        return Ok(HELP.to_string());
    }
    let form = HELP.lines().find(|line| {
        line.strip_prefix("cotx ")
            .and_then(|rest| rest.split(' ').next())
            .is_some_and(|names| names.split('|').any(|one| one == name))
    });
    match form {
        Some(form) if shape(name).is_some() => Ok(form.to_string()),
        _ => refuse(format!("unknown command {name}; see cotx help")),
    }
}

fn run(raw: Vec<OsString>) -> Result<String> {
    let mut words = Vec::with_capacity(raw.len());
    for word in raw {
        match word.into_string() {
            Ok(word) => words.push(word),
            Err(_) => return refuse("an argument is not valid Unicode; retype it"),
        }
    }
    if words.is_empty() {
        return Ok(HELP.to_string());
    }
    if words[0] == "hook" {
        let event = match &words[1..] {
            [event] => event.as_str(),
            _ => "",
        };
        return Ok(ledger_file().map_or_else(
            |cause| {
                let _ = writeln!(std::io::stderr(), "{cause}");
                String::new()
            },
            |file| cotx::hook(event, &file),
        ));
    }
    let mut line = read(&words)?;
    if line.name == "help" {
        return help(line.first());
    }
    let file = ledger_file()?;
    if line.name == "init" {
        return cotx::init(&file, &line.plain);
    }
    if line.name == "hooks" {
        let has = |name: &str| line.options.contains_key(name);
        return cotx::hooks(&file, has("--restore"), has("--leave"));
    }
    if line.name == "skills" {
        return cotx::skills(&file, line.first(), line.option("--name"));
    }
    let takes_room = shape(&line.name).is_some_and(|shape| shape.options.contains(&"--as"));
    if takes_room
        && let Ok(session) = std::env::var("CLAUDE_CODE_SESSION_ID")
        && let Some(known) = cotx::room_of(&file, &session)
    {
        let given = line.options.entry("--as".into()).or_insert(known.clone());
        if *given != known && line.name != "me" {
            return refuse(format!("this chat is {known}, not {given}"));
        }
    }
    let inline = line.options.get("--body").map(String::as_str);
    let from = line.options.get("--body-file").map(String::as_str);
    if let Some(text) = cotx::body(&file, inline, from)? {
        line.options.insert("--body".into(), text);
    }
    let room = line.option("--as");
    let mut ledger = cotx::open(&file)?;
    match line.name.as_str() {
        "issue" => {
            let draft = Draft {
                issuer: room,
                receiver: line.option("--to"),
                path: line.option("--in"),
                title: line.option("--title"),
                uat: line.option("--uat"),
                body: line.option("--body"),
            };
            let (id, already) = match cotx::issue(&mut ledger, &draft)? {
                Issued::New(id) => (id, ""),
                Issued::Already(id) => (id, " already"),
            };
            Ok(format!("{id} issued to {}{already}", draft.receiver))
        }
        "log" => {
            let note = match line.option("--kind") {
                "decision" => Note::Decision,
                "fact" => Note::Fact,
                "incident" => Note::Incident,
                _ => return refuse("--kind must be decision, fact or incident"),
            };
            let id = cotx::log(&mut ledger, note, &page(&line))?;
            Ok(format!("{id} logged"))
        }
        "set" => {
            let key = line.first();
            let id = cotx::set(&mut ledger, key, &page(&line))?;
            Ok(format!("{id} set {key}"))
        }
        "retire" => {
            let key = line.first();
            let id = cotx::retire(&mut ledger, key, room, line.option("--why"))?;
            Ok(format!("{id} retired {key}"))
        }
        "get" => cotx::get(&ledger, &line.plain, line.options.contains_key("--all")),
        "ls" => {
            let path = match (line.plain.first(), line.options.get("--in")) {
                (Some(_), Some(_)) => return refuse("give a path or --in, not both"),
                (Some(path), None) | (None, Some(path)) => path,
                (None, None) => "",
            };
            cotx::ls(&ledger, path, line.page()?, filter(&line))
        }
        "find" => cotx::find(
            &ledger,
            line.first(),
            line.option("--in"),
            line.page()?,
            filter(&line),
        ),
        "me" => cotx::me(&ledger, room),
        name => {
            let Some(step) = Move::named(name) else {
                return refuse(format!("unknown command {name}; see cotx help"));
            };
            let text = line.first();
            let Ok(id) = text.parse() else {
                return refuse(format!("{text} is not a ticket id; give a number"));
            };
            cotx::step(&mut ledger, step, id, room, line.option("--saw"))?;
            Ok(format!("{id} {} by {room}", step.rule().done))
        }
    }
}

fn filter(line: &Line) -> Filter<'_> {
    let given = |name: &str| line.options.get(name).map(String::as_str);
    Filter {
        kind: given("--kind"),
        room: given("--room"),
        old: line.options.contains_key("--old"),
    }
}

fn page(line: &Line) -> Page<'_> {
    Page {
        room: line.option("--as"),
        path: line.option("--in"),
        title: line.option("--title"),
        body: line.option("--body"),
    }
}

fn read(words: &[String]) -> Result<Line> {
    let Some((name, rest)) = words.split_first() else {
        return refuse("no command; see cotx help");
    };
    let asks = |word: &str| word == "-h" || word == "--help";
    let name = if asks(name) { "help" } else { name.as_str() };
    let Some(shape) = shape(name) else {
        return refuse(format!("unknown command {name}; see cotx help"));
    };
    let mut options = HashMap::new();
    let mut plain = Vec::new();
    let mut rest = rest.iter();
    while let Some(word) = rest.next() {
        if asks(word) {
            return Ok(Line {
                name: "help".into(),
                options: HashMap::new(),
                plain: if name == "help" {
                    plain
                } else {
                    vec![name.into()]
                },
            });
        }
        if !word.starts_with("--") {
            plain.push(word.clone());
            continue;
        }
        let value = if shape.flags.contains(&word.as_str()) {
            String::new()
        } else if shape.options.contains(&word.as_str()) {
            match rest.next().filter(|value| !value.starts_with("--")) {
                Some(value) => value.clone(),
                None => return refuse(format!("{word} has no value; write {word} <value>")),
            }
        } else {
            return refuse(format!("unknown option {word} for {name}; see cotx help"));
        };
        if options.insert(word.clone(), value).is_some() {
            return refuse(format!("{word} is given twice; give it once"));
        }
    }
    if plain.len() < shape.least {
        return refuse(format!("{name} needs an id, key or words; see cotx help"));
    }
    if let Some(extra) = plain.get(shape.most) {
        return refuse(format!(
            "unexpected argument {extra}; quote values that hold spaces"
        ));
    }
    Ok(Line {
        name: name.into(),
        options,
        plain,
    })
}

fn ledger_file() -> Result<PathBuf> {
    if let Some(file) = std::env::var_os("COTX_DB").filter(|file| !file.is_empty()) {
        return Ok(PathBuf::from(file));
    }
    match std::env::current_exe() {
        Ok(program) => Ok(program.with_file_name("ledger.db")),
        Err(cause) => Err(Error::Refused(format!(
            "cannot find the program folder ({cause}); set COTX_DB"
        ))),
    }
}
