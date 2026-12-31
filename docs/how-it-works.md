# How it works

## Rooms

A room is a role with a code: `MAG`, `ORC`, `SWL`. It has a folder under `projects`. A Claude Code chat opened in that folder is that room. The program starts no chats and sends nothing to them.

## Tickets

A ticket is an order from one room to another: a path (`project/topic`), a title, what must be seen when it is done (`--uat`), and optionally a body.

| Step | Who | From | To |
|---|---|---|---|
| `issue` | the issuer | | `issued` |
| `accept` | the receiver | `issued`, `waiting` | `accepted` |
| `wait` | the receiver | `accepted`, `waiting` | `waiting` (for the owner) |
| `deliver` | the receiver | `accepted`, `waiting` | `delivered` |
| `check` | the issuer | `delivered` | `closed` |
| `reject` | the issuer | `delivered` | `accepted` |
| `cancel` | the issuer | any open state | `cancelled` |

Every step but `accept` needs `--saw`: what was seen, asked or why. A room cannot issue to itself. `closed` and `cancelled` are final. These are the rules the program enforces. Who should order from whom is written in the rules the rooms read, not enforced.

## An order from owner to closed

This is what the files of the departments `myelin`, `orc` and `software` tell the rooms to do.

```mermaid
sequenceDiagram
    actor Owner
    participant MAG
    participant ORC
    participant SWL
    participant SWD
    Owner->>MAG: types the order
    MAG->>ORC: issue
    ORC->>SWL: accept, then issue
    SWL->>SWD: accept, then issue
    SWD->>SWL: accept, work, deliver
    SWL->>SWD: check or reject
    SWL->>ORC: deliver
    ORC->>SWL: check or reject
    ORC->>MAG: deliver
    MAG->>ORC: check or reject
    MAG->>Owner: tells what is done and where
```

A room acts only when its chat is woken. `cotx` itself opens and wakes nothing. The rooms wake each other through the app: after `issue`, `deliver` or `reject` the rules ask a room to send the other room's chat the ticket number and nothing else. That works where the app has a tool to message a chat and both chats run in the same permission mode; in another mode the message waits for your yes in the receiving chat. You open the first chat of each room yourself. Where there is no such tool or no open chat, the room tells you which room to open and in which folder, and you type a short word there.

## The room card

`cotx me --as <room>` prints the card with every line on it; a long one is shortened, and the settled list (item 6) is capped there too. The start hook shows the same card to the chat, fitted to 9,900 characters.

1. The room's code and name, the full path of its folder (at the start of a chat also a line saying the chat is already in it, so it does not go looking for `work/` elsewhere), then what it is, when it is used, what it needs, does and does not do.
2. Tickets where it is this room's turn. The assistant room also sees questions that other rooms have asked you.
3. Its flows: when each is used and, where the room takes part, the steps with who does them and which skill they need.
4. Its skills: name and a short description. A set you added later is one line.
5. Rules: its own in full; shared ones, and in a child room those written for its lead, as one short line. The room's permission rule comes first, then rules set or changed with `cotx set`, newest first, then the rules that came with the department: the room's own, then the shared ones. Only the newest text of a rule is shown.
6. What is settled, in every room: the titles of the `decision` rows and then of the `fact` and `incident` rows, newest first, one line each with its number, so a chat can answer what another room was told. Titles are cut at 160 characters. Tickets, typed prompts, rules and rows whose title starts `asked:` are not listed. The list takes at most 4,000 characters and only what the lines above leave free; the oldest facts drop first, then the oldest decisions, and a last line counts them.

At the start of a chat the card shows at most 8 tickets, and an own rule or the steps of a flow longer than 900 characters (2,000 for the permission rule) are cut, with the command that prints the whole text. When the card is still too long, lines are taken in this order until it is full, whole lines only: tickets, permission rule, set or changed rules, the room's own rules, flows, shared rules, skills. A line that does not fit is passed over and a shorter one after it may still go in. The last line counts what was left out of each kind; `cotx me --as <room>` shows all of it.

The rest is read with `cotx get <key> ...`, several keys in one call; the home's `CLAUDE.md` and the shared rule `index` tell a room to read a step that way. For a skill, `cotx get skill:<ROOM>/<name>` prints its whole file and the folder where its other files lie, so a chat stays in its own folder. Skills are not put in `.claude\skills`: Claude Code would then add the name and description of every one of them to every chat.

## The two hooks

`init` writes them into each room folder's `.claude\settings.json`.

**At the start of a chat** (`cotx hook start`): it finds the room from the chat's folder, the nearest room folder that contains it. It prints the card, notes which room this chat is, stores any prompts that could not be stored earlier, removes half-written `.tmp` files over an hour old from `.cotx\waiting`, and makes the day's backup. A chat outside every room folder gets nothing.

**At each prompt** (`cotx hook say`): it records what you typed as a `said` row under the room's folder path, with known secret shapes masked ([what gets through](../KNOWN-ISSUES.md#secrets)). Prompts of subagents and task notices are left out. If the ledger cannot be written, the words wait in `.cotx\waiting` until the next start.

A hook that fails prints a line and lets the chat go on.

## What is stored where

| Place in the home | What |
|---|---|
| `.cotx\ledger.db` | every ticket, step, log entry, typed prompt, room, rule and flow |
| `.cotx\backup\` | one copy of the ledger a day, the last 14 |
| `.cotx\chats\` | which room each chat is |
| `.cotx\waiting\` | prompts not yet stored |
| `.cotx\praxis\` | what `init` reads |
| `.cotx\skills\` | the skills; the ledger holds their index |
| `CLAUDE.md` | the first instructions for every chat in the home |
| `projects\<room folder>\` | the room's files and its `.claude\settings.json` |

The ledger is a SQLite file. Rows are added. In normal use `cotx` neither edits nor deletes history; whoever owns the machine can remove the triggers and edit the file.

See also: [commands.md](commands.md), [departments.md](departments.md), [KNOWN-ISSUES.md](../KNOWN-ISSUES.md).
