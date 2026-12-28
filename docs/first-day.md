# First day

One small order with the praxis `software-house`, meant for a first sitting of about 15 minutes (not timed).

A praxis is a whole practice, ready to work: its rooms, rules, flows and skills. The word is Greek for doing; in the brain it is the learned skill that takes several regions at once.

How to read this page: the `cotx` commands were run. **What a chat says or does is described from the department files, not seen**: this page was written without running Claude Code.

## Before you start

Install `software-house`: [install.md](install.md), with the PATH kept for your account. The developer room works in a Git repository, so have Git; the example script needs Node.

In a terminal, check:

```powershell
cotx me --as MAG
```

You see the card of your assistant room, ending in its flows and rules.

## 1. Give the order

Open Claude Code in `<home>\projects\myelin`. Claude Code may ask you to trust the folder or its hooks.

*Described, not seen:* at the start the chat is shown the card of `MAG`.

Type something like:

> Make a small script count.js that counts the words in a text file, in a new git repository under projects/software/work. Done means: node count.js sample.txt prints the right number.

*Described, not seen:* the room issues one ticket to `ORC` and tells you it is on its way.

## 2. Wake the next rooms

`cotx` itself opens and wakes nothing, and you open the first chat of each room yourself. *Described, not seen:* where your app has a tool to message a chat, the rooms then wake each other with the ticket number, at once if the chats run in the same permission mode, otherwise after your yes in the receiving chat. A room with no such tool, or no open chat to send to, tells you which room to open and in which folder; type a short word there such as `go`. The order of the rooms:

| Open Claude Code in | Room | What it should do |
|---|---|---|
| `projects\orc` | ORC | accept, plan, issue to `SWL` |
| `projects\software` | SWL | accept, issue to `SWD` |
| `projects\software\developer` | SWD | write the test and the script, deliver |
| `projects\software` | SWL | check it, deliver to `ORC` |
| `projects\orc` | ORC | check it, deliver to `MAG` |
| `projects\myelin` | MAG | run it, check or reject, tell you |

If you are not sure whose turn it is, look at the ledger.

## 3. Look at the ledger

In your own terminal:

```powershell
cotx ls
cotx me --as ORC
cotx find "count.js"
```

`me` shows the tickets waiting for a room; a line ends in what the room should do next, such as `-> accept`. Take a ticket number from `find` and run `cotx get <number>`: the order, its state, and every step with who, when and what was seen.

## 4. If a room asks you something

A question for you appears as a `wait` step. *Described, not seen:* `MAG` tells you which chat to open; type the answer in that chat.

## 5. Send work back

*Described, not seen:* `MAG` checks the result and closes its ticket before it tells you it is done. A closed ticket stays closed, so if you are not content, type in the `MAG` chat what is wrong. That becomes a new order.

While a ticket is still `delivered`, you can also send it back yourself, acting as its issuer:

```
cotx reject <number> --as MAG --saw "The count is wrong for an empty file"
```

Next: [how-it-works.md](how-it-works.md), [make-it-yours.md](make-it-yours.md).
