# Known issues

## Secrets

- Masking is a list of shapes, not a guarantee. A value of no known shape with no label before it is written as it is.
- An all-letter value under 20 characters after `token`, `secret`, `api key` or `Bearer` is not masked. In an `Authorization: Bearer` header it is masked from 8 characters.
- Known shapes are matched by their prefix and a least length: a shortened or future form gets through, and so do PyPI tokens not starting `pypi-AgE`. Not matched at all: among others `hf_`, `ASIA`, `dop_v1_`, `AccountKey=`, Telegram bot tokens, `Basic` headers, `https://TOKEN@host`.
- In a URL query only `key`, `api_key`, `token`, `access_token`, `refresh_token`, `secret`, `client_secret`, `password`, `sig` and `signature` are looked at, and a value that does not look like a secret stays. A `key` or `sig` made only of words and numbers joined by `-`, `_` or `.` stays; a hash or UUID given as one of these is masked.
- A row written before a shape was added keeps its text: the log cannot be changed.
- Masking applies to what `cotx` writes. It does not stop a room from reading a file or printing it.
- Rooms opening secret files: reduced, not solved. In a trial, a software room printed a whole repository file by file, including a file that held a password, into its own chat. `init` now writes deny rules for the usual secret file names into each room folder ([what they stop and do not stop](docs/install.md#secret-files-a-room-may-not-read)). Not yet tried with a live chat. A program the room runs and a file with another name get through. Keep secrets out of the repositories rooms work in.
- Every prompt you type in a room folder is stored in the ledger and in its backups. A row is not removed by any command.

## Orders

- A second order that differs from an earlier one only in a masked value counts as repeated, as long as nobody has taken a step on the earlier one. The earlier number is returned.
- A closed or cancelled order cannot be reopened. Issue a new one.

## Rules and rooms

- `retire` hides a rule, flow or skill entry; it deletes nothing. Its older text stays in the ledger and its backups. Room cards and permission rules cannot be retired.
- `set` checks which room `--as` names, and that name is not proven. It stops a room from changing another room's card or rules by mistake or under its own name; it is not a lock. A terminal, or a chat where the start hook has not run, can pass `--as ORC` and change anything.
- A room may still change the text of its own card, rules and flows, including what it must not do and its `tools` line. A department lead may change a shared rule of its rooms.
- `set` reads the kind and parent of a room from its card. A home with no `orchestrator` room has nobody who may set shared keys or add a room.
- A room is whatever `--as` says. Only a chat where the start hook has run is held to its own room; a terminal can name any room.
- The owner's yes to production is a rule for the rooms. `cotx` does not stop a release without it. Protect the production branch or environment on your Git host.
- A room added with `set` gets no folder and no hooks.
- `cotx` opens and wakes no chat. The rules ask a room to send the ticket number to the other room's chat, which needs an app with a tool for that, chats in the same permission mode (else your yes in the receiving chat) and a first chat of each room opened by you. Not yet tried with this set of departments.
- Changed department files do not update keys that are already in the ledger.

## Limits

- A body given with `--body` goes on the command line, which Windows limits to about 32,000 characters. Use `--body-file` for a longer one.
- `--body-file` refuses a file by its name and folder, using the shipped deny list and `.cotx\praxis\departments\core\deny.json`. A copy or a hard link under another name is read, and so is a file that only a line in a room's `settings.json` names. `--body -` reads whatever is piped in.
- The room card printed at chat start holds 9,900 characters. What does not fit is counted in its last line and read with `cotx me --as <room>`; a home with many rules will not have them all in front of the chat.
- `cotx --version` is refused. `cotx help` shows the version.

## Files

- Creating the ledger needs a file system with hard links.
- A crash in the hook can leave a `.tmp` file in `.cotx\waiting`. The next start of a room chat removes it once it is over an hour old; what it held is not stored.
- `cotx skills` groups by names, not by meaning, and there is no command to take a set out again.
- A room finds a skill of an added set by keyword: the words must be in its name or description. When no row holds every word, rows that hold some are listed as near matches.
- Near matches are chosen by the words of three letters or more. A row that holds only a shorter word, such as `C#`, is listed when the search has no longer word that matches.
- `cotx get skill:<ROOM>/<name>` prints the skill's file as it is on disk. A secret someone wrote into that file is not masked.
- `cotx retire` needs this version. An earlier build opened on the same ledger shows the reason as the text of the rule.
- Backups are made at chat start, one a day, the last 14 kept, on the same disk as the ledger.
- History is protected against normal use only. Whoever owns the machine can remove the triggers and edit the file.

## Platforms

- The tests and a release build pass on GitHub's Windows, macOS and Linux machines (`.github/workflows/ci.yml`). The installer and the install steps have only been run on Windows, and no chat has worked with Cortex on macOS or Linux.
- The project room, and each praxis (`accounting-office`, `software-house`, `web-studio`) as a whole set, have not been tried in live chats.
- The setup path (`fde`), installed by hand, has been run twice from the first message to the hand-over: one model (Claude Sonnet), a made-up client and a calculation job each time, a played owner, chats started with `claude -p`, a second folder standing for the client's machine. Both final jobs came out right. In neither run did a chat do the connect step as written: with nothing to connect, the second run said so but named no file it had read, after the wording had been changed for that. Not seen: a real client or second computer, the installer's page for it, a tool to connect, rooms that message each other or use subagents.
- Seen in those two runs: a room could not write another room's permission file, so a person added the locks; a run took about 9 million tokens, cached input included; the second run never asked what had gone wrong before, and its sheet for the client did not say how to remove Cortex; the price script it wrote did not read a wording that none of the six past jobs used, and the room made that bill by hand.
- **`bridge-card`, `service-handoff` and `service-reply` are new.** They install and the flows name them, but no chat has worked with them on a real board or a real customer yet.
