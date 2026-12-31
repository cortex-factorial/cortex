# Commands

Every example was run in order in one new home with the department `software`, on Windows. Lines starting with `>` are typed, the rest is printed. Numbers and dates will differ on your machine. Long output is cut where marked.

`issue`, `log` and `set` take a long body in two more ways: `--body-file <path>` reads a file, and `--body -` reads standard input. The text must be UTF-8, not empty and at most 1,000,000 bytes. Known secret shapes are masked as always. A file that the [secret-file deny list](install.md#secret-files-a-room-may-not-read) names is not read. In Windows PowerShell 5.1 a pipe can turn letters outside English into `?`; use `--body-file` there.

Common to all commands: `--as` is the room that acts. In a chat where the start hook has run it may be left out. Every command takes each option once. `cotx` finds its ledger beside `cotx.exe`, or in the file named by the variable `COTX_DB`.

## init

```
cotx init [<name> ...]
```

A praxis (*prâxis*) is a mini harness for one kind of workplace: its roles, flows, rules and skills. It is named after the Greek word for doing. A name is a praxis or a single department. Without names it lists both. With names it creates or extends the home. See [install.md](install.md).

```
> cotx init
praxis:
accounting-office: an office that keeps the books of its clients (accounting, project, service, bridge)
software-house: a house that builds and mends software for its clients (software, project, service, bridge)
web-studio: a studio that makes web sites and sales material for its clients (web, project, service, bridge)
department:
accounting: a small company's papers: receipts, invoices, slips, customer billing, month-end (2 rooms)
bridge: people who work on an outside board (Trello, Notion, ClickUp) and install nothing (1 rooms)
project: work for a client that runs over weeks and has to be kept together (1 rooms)
service: customers who write in with a fault, a question or a wish (1 rooms)
software: an app, an API, a web app or a script that is built, tested and put online (4 rooms)
web: a web site, a landing page and sales material: pictures, clips, posts, advertisements (2 rooms)
choose: cotx init <name> [<name> ...]
```

```
> cotx init software-house
bridge: added 9 rows, 1 skills in the index
core: added 12 rows, 0 skills in the index
myelin: added 8 rows, 0 skills in the index
orc: added 13 rows, 2 skills in the index
project: added 8 rows, 0 skills in the index
service: added 12 rows, 2 skills in the index
software: added 104 rows, 6 skills in the index
open a chat in:
C:\Users\you\cortex\projects/bridge
C:\Users\you\cortex\projects/myelin
C:\Users\you\cortex\projects/orc
C:\Users\you\cortex\projects/project
C:\Users\you\cortex\projects/service
C:\Users\you\cortex\projects/software
C:\Users\you\cortex\projects/software/developer
C:\Users\you\cortex\projects/software/tester
C:\Users\you\cortex\projects/deploy
```

## skills

```
cotx skills <folder> [--name <set>]
```

Takes in a set of skills from any folder: copies them to `.cotx\skills\<set>` and puts the name and description of each into the ledger. The name of the folder is used when `--name` is left out. Run again, it replaces what changed. It runs nothing and takes over no hooks. More: [make-it-yours.md](make-it-yours.md#add-skills-from-anywhere).

```
> cotx skills C:\Users\you\Downloads\some-skills --name some
some: 329 new, 0 changed, 329 in the index
groups: cotx ls home/skill/some
find one: cotx find "<word>" --in home/skill/some
hooks not taken over: C:\Users\you\Downloads\some-skills\hooks
```

## hooks

```
cotx hooks [--restore|--leave]
```

Names the rooms whose `settings.json` lacks the two hooks of Cortex. With `--restore` it puts them back beside the hooks and settings that are there, adds the missing [secret-file deny lines](install.md#secret-files-a-room-may-not-read) behind your own, and keeps the old file as `settings.before-cotx.json`. It changes only a file that lacks a hook, and refuses one it cannot read as JSON. `--leave` keeps the owner's no in the ledger: the card stays quiet until another room or another hook is missing.

```
> cotx hooks
projects/software: missing SessionStart and UserPromptSubmit
put them back, other hooks stay: cotx hooks --restore
the owner says no: cotx hooks --leave
```

## issue

```
cotx issue --as <room> --to <room> --in <path> --title T --uat U [--body B]
```

Orders work from another room. `--in` is `project/topic`. `--uat` is what must be seen when it is done. `--title` has at most 200 characters. The same order sent again, before anybody has taken a step on it, prints the first number with `already`.

```
> cotx issue --as MAG --to ORC --in tools/wordcount --title "A script that counts the words in a file" --uat "node count.js sample.txt prints 12"
110 issued to ORC
```

## me

```
cotx me --as <room>
```

The room card: who the room is, what waits for it, its flows with their steps, its skills and its rules. No flow, skill or rule is left out here, though a long line, such as a shared rule, is shortened and ends in …; the card a chat gets at its start is fitted to 9,900 characters ([the room card](how-it-works.md#the-room-card)).

```
> cotx me --as ORC
ORC: ORC
your folder: C:/Users/you/cortex/projects/orc
kind: orchestrator
when: always
does: Plans an order, hands it to lead rooms, checks, delivers; Keeps what is shared: the ledger (cotx, backups), library, scripts, rules, skills, departments
does not: Does what a department with a room does; Changes cotx itself; Switches on a hook without the owner's yes
110  A script that counts the words in a file  -> accept
flow:ORC/job  one delivery covers it, and it is shared (two projects use it) or no lead room anywhere under cotx ls projects…
  take orchestrator > plan orchestrator (orc-checks) > hand out orchestrator (orc-order) > make worker > check orchestrator (orc-checks) > deliver orchestrator
flow:ORC/sent-back  a result fails a check, or your own delivery comes back
  say orchestrator > mend worker > again orchestrator (orc-checks) > change orchestrator (orc-order) > stop orchestrator
flow:ORC/split  not shared, and a lead room does this kind of work, also when the ticket names another project, or the work ne…
  plan orchestrator (orc-checks) > issue orchestrator (orc-order) > nudge orchestrator > work lead > check orchestrator (orc-checks) > deliver orchestrator
flow:ORC/stuck  cotx me shows a ticket not taken or waiting, or a room cannot go on
  late orchestrator > tool orchestrator > decide orchestrator > escalate orchestrator > answer owner
skills: cotx get skill:ORC/<name>
skill:ORC/orc-checks  Use when ORC plans a ticket or checks a result: one check for every uat item tha…
skill:ORC/orc-order  Use when ORC hands work to a subagent or writes a ticket to another room: an ord…
rule:ORC/ledger-first  Work from the ledger, not from the memory of this chat: cotx me --as ORC first, and compare the plan with the child tickets already issued; nothing is issued twice. A chat that was compacted or woken again does not know what it has already done.
... (17 more lines)
```

## accept

```
cotx accept <id> --as <room> [--saw S]
```

The receiver takes the ticket.

```
> cotx accept 110 --as ORC
110 accepted by ORC
```

## wait

```
cotx wait <id> --as <room> --saw "<question to the owner>"
```

The receiver marks that the owner has to answer. It sends nothing to anybody.

```
> cotx wait 110 --as ORC --saw "Count a hyphenated word as one or two?"
110 waiting by ORC
```

## deliver

```
cotx deliver <id> --as <room> --saw S
```

The receiver hands it back, with what was run and seen.

```
> cotx deliver 110 --as ORC --saw "Ran node count.js sample.txt: 12"
110 delivered by ORC
```

## reject

```
cotx reject <id> --as <room> --saw S
```

The issuer sends a delivery back. The ticket is `accepted` again.

```
> cotx reject 110 --as MAG --saw "sample.txt is missing"
110 rejected by MAG
```

```
> cotx deliver 110 --as ORC --saw "Added sample.txt; ran it again: 12"
110 delivered by ORC
```

## check

```
cotx check <id> --as <room> --saw "pass <proof>"
```

The issuer passes a delivery. The ticket is closed.

Give one `--saw` for each item of `--uat`, in order. Items are the numbers `1)` or `1.` in the text, or its lines; a text with neither is one item. Each answer begins with `pass` and names what you opened, ran or counted: a file, a number or a command result. Anything else, such as `partly` or `fail`, leaves the ticket open. The program looks at the form only; whether the work is right is judged by the room.

```
> cotx check 110 --as MAG --saw "pass ran it myself: 12"
110 checked by MAG
```

## get

```
cotx get <id|key> ... [--all]
```

One row or the newest text of a key. For a ticket it also shows every step. `--all` prints long text whole.

Several ids or keys may stand in one call, so a room reads what a step needs at once. Each page starts with a line `== <what was asked>`; one that is not there prints its refusal line in its place and the others are still shown. The call fails only when none is found.

For a skill it prints the whole `SKILL.md` and the full path of its folder.

```
> cotx get 110
110  2026-12-28T04:11:22Z  MAG  issue  tools/wordcount
A script that counts the words in a file
to: ORC  state: closed
uat: node count.js sample.txt prints 12
  111  2026-12-28T04:11:22Z  ORC  accept  
  112  2026-12-28T04:11:22Z  ORC  wait  Count a hyphenated word as one or two?
  113  2026-12-28T04:11:22Z  ORC  deliver  Ran node count.js sample.txt: 12
  114  2026-12-28T04:11:22Z  MAG  reject  sample.txt is missing
  115  2026-12-28T04:11:22Z  ORC  deliver  Added sample.txt; ran it again: 12
  116  2026-12-28T04:11:22Z  MAG  check  pass ran it myself: 12
```

## cancel

```
cotx cancel <id> --as <room> --saw S
```

The issuer ends an open ticket.

```
> cotx issue --as MAG --to ORC --in tools/old --title "An order nobody needs" --uat "nothing"
117 issued to ORC
```

```
> cotx cancel 117 --as MAG --saw "Ordered by mistake"
117 cancelled by MAG
```

## log

```
cotx log --as <room> --in <path> --kind decision|fact|incident --title T [--body B]
```

Writes down something that is not an order.

```
> cotx log --as MAG --in tools/wordcount --kind decision --title "Hyphenated words count as one" --body "The owner said so"
119 logged
```

## find

```
cotx find "<words>" [--in <path>] [--kind K] [--room R] [--old] [--page N]
```

Keyword search: a row must hold all the words. Decisions come first among the first hits. When no row holds them all, rows holding some of them are listed instead, best first, under the line `near matches`; they show no text, open one with `cotx get`. Thai is written without spaces, so for near matches a Thai word is also compared three characters at a time. A word of one or two characters has no index and is looked for row by row; rows with it in the title come first. Five rows are shown a page; a last line says how many more there are and how to see them. Only the newest text of a key is searched; `--old` adds the replaced ones, after the current rows. `--kind` keeps one kind of row (decision, fact, incident, said, set, issue, accept, deliver, wait, check, reject, cancel) and `--room` the rows one room wrote.

```
> cotx find "hyphenated words"
1 found
119  2026-12-28  decision  Hyphenated words count as one  [tools/wordcount]
The owner said so
```

```
> cotx find "words" --in tools
2 found
119  2026-12-28  decision  Hyphenated words count as one  [tools/wordcount]
The owner said so
110  2026-12-28  issue  A script that counts the words in a file  [tools/wordcount]
uat: node count.js sample.txt prints 12
```

## ls

```
cotx ls [path|--in <path>] [--kind K] [--room R] [--old] [--page N]
```

Walks the ledger by path. A replaced text of a key is not listed or counted; `--old` shows it, marked with the number that replaced it. `--kind` and `--room` filter the rows and the counts, as in `find`; `--in <path>` is another way to write the path.

```
> cotx ls
the ledger
  home/  103
  projects/  6
  tools/  3
```

```
> cotx ls tools/wordcount
tools/wordcount
  119  2026-12-28  decision  Hyphenated words count as one
  110  2026-12-28  issue  A script that counts the words in a file
```

## set

```
cotx set <key> --as <room> --in <path> --title T [--body B]
```

Puts a new text on a key: `room:<ID>`, `rule:<name>`, `flow:<name>`, `skill:<name>`, or `rule:<ROOM>/<name>` for one room. A room sets its own rules, flows and card; what is shared belongs to the orchestrator. Who may set which key: [make-it-yours.md](make-it-yours.md).

```
> cotx set rule:answer-style --as ORC --in home/rule --title "Answer in five lines at most." --body "Answer in five lines at most."
120 set rule:answer-style
```

```
> cotx get rule:answer-style
120  2026-12-28T04:11:22Z  ORC  set  home/rule
Answer in five lines at most.
key: rule:answer-style
1 older, the last of them: cotx get 7
Answer in five lines at most.
```

## retire

```
cotx retire <key> --as <room> --why W
```

Withdraws a rule, a flow or a skill entry. It writes a new row; the older rows stay and `cotx get <number>` still shows them. The key leaves the cards, `find` and `ls`. Running `init` or `skills` again does not bring it back; `set` does. A room may retire what it may `set`. Room cards and permission rules cannot be retired.

```
> cotx set rule:MAG/greeting --as MAG --in home/rule --title "Greeting" --body "Say good morning first"
180 set rule:MAG/greeting
> cotx retire rule:MAG/greeting --as MAG --why "The owner asked for no greeting"
181 retired rule:MAG/greeting
> cotx get rule:MAG/greeting
181  2026-12-31T03:54:10Z  MAG  retire  home/rule
key: rule:MAG/greeting
1 older, the last of them: cotx get 180
retired; cotx set brings it back
why: The owner asked for no greeting
```

## help

```
cotx help [command]
```

Prints the forms. `cotx` with no argument, `cotx -h` and `cotx --help` do the same. With a command, as in `cotx help find` or `cotx find --help`, only its form is printed.

```
> cotx help
cotx 1.0.0
cotx init [<name> ...]
cotx skills <folder> [--name <set>]
cotx hooks [--restore|--leave]
cotx issue --as <room> --to <room> --in <path> --title T --uat U [--body B]
  or --body-file F for --body; --body - reads standard input
cotx accept <id> --as <room> [--saw S]
cotx deliver|reject|cancel <id> --as <room> --saw S
cotx check <id> --as <room> --saw "pass <proof>"  (one --saw for each uat item)
cotx wait <id> --as <room> --saw "<question to the owner>"
cotx log --as <room> --in <path> --kind decision|fact|incident --title T [--body B]
cotx set <key> --as <room> --in <path> --title T [--body B]
cotx retire <key> --as <room> --why W
cotx get <id|key> ... [--all]
cotx ls [path|--in <path>] [--kind K] [--room R] [--old] [--page N]
cotx find "<words>" [--in <path>] [--kind K] [--room R] [--old] [--page N]
cotx me --as <room>
cotx help [command]  (also -h, --help)
keys: room:<ID>  rule|flow|skill:<name> for all, :<ROOM>/<name> for one
```

## hook

`cotx hook start` and `cotx hook say` are for Claude Code, not for typing. See [how-it-works.md](how-it-works.md#the-two-hooks).

## Refusals

A refused command writes nothing, prints one line and exits with code 1.

| Command | It prints | What to do |
|---|---|---|
| `cotx check 110 --as MAG --saw again` | `refused: ticket 110 is closed; check needs it delivered` | A closed ticket stays closed. Issue a new one. |
| `cotx check 121 --as MAG --saw again` | `refused: ticket 121 is issued; check needs it delivered` | Wait until the receiver has delivered. |
| `cotx check 121 --as MAG --saw partly`, once it is delivered | `refused: answer 1 does not begin with pass (partly, not run or not seen is no pass)` and how to write it | Reject it with what is wrong, or issue a ticket for the part that is left. |
| `cotx deliver 121 --as ORC`, once ORC has accepted it | `refused: missing or blank: --saw; deliver needs what was seen, asked or why` | Add `--saw` with what you ran and saw. |
| `cotx check 121 --as ORC --saw fine`, once it is delivered | `refused: only MAG may check ticket 121, not ORC` | Only the issuer checks. Let that room do it. |
| `cotx set rule:SWD/permission --as SWT --in home/rule --title t` | `refused: only ORC may set rule:SWD/permission, not SWT` | A room changes what is its own. Ask the room that is named. |
| `cotx issue --as MAG --to NOPE --in a --title t --uat u` | `refused: no room NOPE; name a room that exists` | Use a room id that exists, or install its department. |
| `cotx issue --as MAG --to MAG --in a --title t --uat u` | `refused: --to is the issuer MAG; name another room` | Name another room. |
| `cotx issue --as MAG --to ORC --in a` | `refused: missing or blank: --title, --uat; give each a value` | Give every option that is named. |
| `cotx log --as MAG --in a//b --kind fact --title t` | `refused: --in a//b has an empty or space-edged part; write project/topic` | Write the path as `project/topic`. |
| `cotx get 99999` | `refused: no row or key 99999; try cotx find or cotx ls` | Look for the number with `cotx find` or `cotx ls`. |
| `cotx accept abc --as ORC` | `refused: abc is not a ticket id; give a number` | Give the number that `issue` printed. |
| `cotx me` | `refused: missing or blank: --as; name your room` | Add `--as <room>`. |
| `cotx --version` | `refused: unknown command --version; see cotx help` | `cotx help` shows the version in its first line. |
| `cotx init nothing` | `refused: no praxis or department nothing; cotx init lists them` | Run `cotx init` to see the names. |
| `cotx log --as ORC ...` in the chat of MAG | `refused: this chat is MAG, not ORC` | A chat acts only as its own room. Send a ticket to the other room. |
| `cotx ls` with a wrong `COTX_DB` | `refused: no ledger at C:/Users/you/none.db; point COTX_DB at your ledger` | Point `COTX_DB` at your ledger, or remove the variable. |
