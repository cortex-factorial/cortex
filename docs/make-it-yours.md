# Make it yours

You can ask a room to make a change, or run the commands yourself. `--as` says which room is writing, and `set` is limited by it:

| Key | Who may set it |
|---|---|
| `rule:<name>`, `flow:<name>`, `skill:<name>` for all rooms | the orchestrator (ORC) |
| a new `room:<ID>` | the orchestrator |
| `rule:`, `flow:`, `skill:<ROOM>/<name>` | that room and the orchestrator |
| `rule:<ROOM>/<name>` that the department shares | also the department lead (the `[HQ]` room that is the parent) |
| `room:<ID>` | that room, but not its folder, kind or parent; and the orchestrator |
| `rule:<ROOM>/permission` | the orchestrator, never the room itself |
| the orchestrator's permission and folder | the assistant (MAG) |

A rule is shared when two or more rooms of the department hold a text for it that the lead did not write, such as the rules `init` gives to every room of a department. In the shipped departments the leads are SWL, WEL, ACK, PRJ, SVC and BRG; the setup department has the assistant MAG alone.

The name after `--as` is not proven. See [KNOWN-ISSUES.md](../KNOWN-ISSUES.md).

## Change a rule, a flow or a room

`set` replaces the whole text of a key. Read it first with `cotx get <key>`. The older text stays, and `get` points to it.

A rule for every room, and one for a single room:

```powershell
cotx set rule:answer-style --as ORC --in home/rule --title "Answer in five lines at most." --body "Answer in five lines at most."
cotx set rule:MAG/greeting --as MAG --in home/rule --title "Greeting" --body "Start the day with the list of open tickets."
```

A room card shows the title of a shared rule, so put the point there (200 characters at most). For the room's own rule it shows the body.

A flow says, for one case, which room hands work to which, and which step it goes back to when a check fails. It is text, one step a line. This replaces the build flow of the software lead with a short one:

```powershell
cotx get flow:SWL/build
cotx set flow:SWL/build --as SWL --in home/flow --title "a script is made or changed" --body "make | who: SWD | passes: the test failed first, now passes`ncheck | who: SWL | passes: run by yourself | fails: make"
```

(`` `n `` is a new line in PowerShell.)

A room is the key `room:<ID>`. `--title` is its name, `--in` is its folder, and the body is the lines of its card:

```powershell
cotx get room:SWT
cotx set room:SWT --as ORC --in projects/software/tester --title "Tester" --body "kind: child room`nparent: SWL`nwhen: there is a staging server`nneeds: a staging address and a test account`ndoes: Tests on staging`ndoes not: Changes code; Tests on production"
```

## Add a department

This example was installed and its cards were printed. Make these files under `<home>\.cotx`.

`praxis\departments\kitchen\agent.json`:

```json
{ "suits": "planning meals and shopping lists",
  "rooms": [
    {"id":"KIT","name":"Kitchen lead","kind":"[HQ]","parent":"ORC","when":"meals are planned","needs":"who eats and what they cannot eat","folder":"projects/kitchen","does":["Turns a request into tickets","Checks what the cook delivers"],"does_not":["Buys anything"]},
    {"id":"COK","name":"Cook","kind":"child room","parent":"KIT","when":"KIT has issued a ticket","needs":"the days and the people","folder":"projects/kitchen/cook","does":["Writes the menu and the shopping list"],"does_not":["Says its own menu is right"]}
  ],
  "projects": [{"id":"kitchen","owner":"KIT"}] }
```

`praxis\departments\kitchen\rule.json`:

```json
[
  {"key":"allergens","project":"kitchen","topic":"check","text":"Every dish names its allergens.","why":"A guest may be allergic."},
  {"key":"prices","room":"COK","topic":"numbers","text":"No price from memory.","why":"An old price looks like a right one."}
]
```

`praxis\departments\kitchen\flow\menu.json`:

```json
{ "flow": "menu",
  "when": "a week of meals is asked for",
  "steps": [
    {"step":"issue","who":"KIT","passes":"one cotx issue to COK with the days and the people","fails":""},
    {"step":"write","who":"COK","passes":"a menu file and a shopping list; cotx deliver with their paths","fails":""},
    {"step":"check","who":"KIT","passes":"the files opened; every dish names its allergens; cotx check or cotx reject","fails":"write"}
  ] }
```

`praxis\departments\kitchen\skill.json`:

```json
["menu-card"]
```

`skills\menu-card\SKILL.md`:

```markdown
---
name: menu-card
description: Use when a menu is written. One line for each dish, its allergens in brackets.
---

# Menu card

One line for each dish: day, dish, (allergens).
```

Then:

```powershell
cotx init kitchen
cotx me --as COK
```

How the files are read:

- `agent.json` is required. The other files are optional.
- Each room of the department gets every flow in `flow\`.
- A rule with `room` goes to that room. A rule with `project` goes to every room of the department. A rule with neither is shared by all rooms, and its key is its `topic`.
- `permission.json` and `tool.json` become a line on each room's card; they grant and block nothing by themselves.
- `projects` is in the shipped departments; the program does not read it.
- `init` adds keys the ledger does not have. Later edits to these files change nothing: use `set`.

## Add skills from anywhere

A repository, a plugin, a folder a friend sent, or an old `.claude\skills`: get the folder onto your machine, then

```powershell
cotx skills C:\Users\you\Downloads\some-skills --name some
```

- A skill is a folder with a `SKILL.md`. `cotx` looks in `skills`, `.claude\skills`, `.agents\skills`, then in the folder itself, also inside category or plugin folders.
- The files are copied to `.cotx\skills\some`. The name and description of each go into the ledger, in groups by category folder or by the words of the names.
- Each room's card gets one line for the whole set. Before a step a room searches it once for the subject of the work (`cotx find "postgres" --in home/skill/some`), and opens only the skill that fits.
- Run it again for a newer version: changed files and descriptions are replaced. Skills that are gone from the new version stay.
- Nothing in the folder is run, and its hooks, commands, agents and settings are not taken over; the last lines say if it has hooks. A room does follow what a skill says, so read a stranger's skills first.

Do not also install the set in Claude Code or leave it in `.claude\skills`: then every chat carries its list again.

## Hooks another installer wrote over

A plugin or skill installer can replace a room's `settings.json`. The card of the assistant room then says that the hooks are not in place, and the assistant tells you what is lost and asks what you want.

```powershell
cotx hooks
cotx hooks --restore
cotx hooks --leave
```

The first names the rooms and what is missing. The second adds the two hooks of Cortex and the missing secret-file deny lines, removes none of your hooks, settings or lines, and keeps the old file as `settings.before-cotx.json`. The third keeps your no: the assistant does not bring it up again until something else is missing. `--restore` does not touch a file with `disableAllHooks`, one that is not valid JSON, or one whose `permissions` or `hooks` have another shape.

## Change which secret files a room may not read

Each room's `.claude\settings.json` has a `permissions.deny` list; you can add or remove lines. `init` copies it from `<home>\.cotx\praxis\departments\core\deny.json` into rooms that have no settings file yet, and leaves a file that is there as it is, so what you removed stays removed. Only `cotx hooks --restore` adds the lines again, when it has to put a hook back.

```json
"Read(//**/secret-notes.txt)"
```

`//**/` means a file of that name anywhere on the machine, `~/` starts at your user folder; see [Claude Code permissions](https://code.claude.com/docs/en/permissions).

The list stops Claude Code's file tools and the shell commands it recognises, such as `cat`. It does not stop a program the room runs, or a secret in a file with another name, and PowerShell commands are not documented as covered. To turn it off, delete the list from the room's file, and make `deny.json` `[]` for rooms made later. More: [install.md](install.md#secret-files-a-room-may-not-read).

## A praxis of your own

A praxis (*prâxis*) is a mini harness for one kind of workplace: its roles, flows, rules and skills. It is named after the Greek word for doing. A file `<home>\.cotx\praxis\<name>.json` names the departments that come together. With the `kitchen` department above, make `praxis\home-kitchen.json`:

```json
{ "suits": "meals for a household, planned over weeks",
  "departments": ["kitchen", "project"] }
```

Then:

```powershell
cotx init home-kitchen
```

`cotx init` with no name lists it with the shipped ones. `core`, `myelin` and `orc` come by themselves. A praxis may not have the name of a department, and every department it names must be there.

## Move a room

Give the room a new folder with `set --as ORC` (`--as MAG` for ORC itself), then run `init` for its department. `init` makes the folder and its hooks. Files in the old folder are not moved.

## Connect a board

The department `bridge` turns cards on an outside board into tickets.

```powershell
cotx init service software bridge
```

*Described from the department files, not seen:* connect the board in Claude Code with a connector you have, open a chat in `projects\bridge`, and say which board to use. The room reads the board when you wake it. `cotx` has no board connection, and this repository holds no connector.

## Safe, and not safe

| Safe | Why |
|---|---|
| `set` on a rule or flow | the older text stays |
| adding your own folder under `.cotx\praxis\departments` and `.cotx\skills`, or your own file under `.cotx\praxis` | upgrades keep it |
| running `init` again | it adds what is missing |

| Breaks things | What happens |
|---|---|
| `set` with only part of a text | the rest is gone from the card |
| `set room:...` with another `--in` | chats in the old folder are no longer that room |
| leaving `kind: assistant` out of the assistant room's body | it no longer sees questions asked in other chats |
| a room added with `set` alone | no folder and no hooks |
| removing `core`, `myelin` or `orc` from `.cotx\praxis\departments` | a new home lacks those rules and rooms, without a warning |
| a JSON mistake in a department file | `init` stops with `malformed JSON` and names no file |
| editing shipped departments or praxis files | the next upgrade replaces them |
| editing or deleting `ledger.db` | history and rooms are lost or changed |
| moving `cotx.exe` | the hooks still call the old path |

`cotx retire <key> --as <room> --why "..."` withdraws a rule, flow or skill entry ([how](commands.md#retire)). No command deletes a row. More limits: [KNOWN-ISSUES.md](../KNOWN-ISSUES.md).
