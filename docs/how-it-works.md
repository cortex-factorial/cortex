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

`cotx me --as <room>` prints the card. The start hook shows the same text to the chat.

1. The room's code and name, then what it is, when it is used, what it needs, does and does not do.
2. Tickets where it is this room's turn, at most 8. The assistant room also sees questions that other rooms have asked you.
3. Its flows, one line each.
4. Rules: its own in full, shared ones as one short line.
5. Keys set under `skill:`, if any.

The rest is read with `cotx get <key>`. The card does not list the skill folders; Claude Code loads skills from files.

## The two hooks

`init` writes them into each room folder's `.claude\settings.json`.

**At the start of a chat** (`cotx hook start`): it finds the room from the chat's folder, the nearest room folder that contains it. It prints the card, notes which room this chat is, stores any prompts that could not be stored earlier, and makes the day's backup. A chat outside every room folder gets nothing.

**At each prompt** (`cotx hook say`): it records what you typed as a `said` row under the room's folder path, with known secret shapes masked. Prompts of subagents and task notices are left out. If the ledger cannot be written, the words wait in `.cotx\waiting` until the next start.

A hook that fails prints a line and lets the chat go on.

## What is stored where

| Place in the home | What |
|---|---|
| `.cotx\ledger.db` | every ticket, step, log entry, typed prompt, room, rule and flow |
| `.cotx\backup\` | one copy of the ledger a day, the last 14 |
| `.cotx\chats\` | which room each chat is |
| `.cotx\waiting\` | prompts not yet stored |
| `.cotx\departments\`, `.cotx\praxis\`, `.cotx\skills\` | what `init` reads and copies |
| `.claude\skills\` | the installed skills |
| `CLAUDE.md` | the first instructions for every chat in the home |
| `projects\<room folder>\` | the room's files and its `.claude\settings.json` |

The ledger is a SQLite file. Rows are added. In normal use `cotx` neither edits nor deletes history; whoever owns the machine can remove the triggers and edit the file.

See also: [commands.md](commands.md), [departments.md](departments.md), [KNOWN-ISSUES.md](../KNOWN-ISSUES.md).
