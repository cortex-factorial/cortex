---
name: software-ticket
description: Use when you issue or split a ticket for an app, an API, a web app, a web page, a script or a change to one, before cotx issue.
version: 0.2.0
license: MIT
source: own
---

# software-ticket

## Needs
The owner's words. For a change: the folder of what is there. Nothing else.

## The ticket
**Facts first.** Underline in the owner's words everything that points at something you do not have: "the usual", "as always", "the same as", a number, a name. Look for each with `cotx find "<words>"` and in the folder. What is left goes to the owner in **one** question, and the ticket goes out in the same turn: it names what is missing and says that its place stays empty until the answer comes. Tell the owner the same. Only a fact that changes what is built holds the ticket back. The answers go on the ticket word for word: `--body "goal: …; for: …; facts: …"`. The room that does the work sees the ticket, not your chat.

**One ticket or two.** Two, when the parts are different files and one could be sent back while the other stands. The part the other builds on goes first; its uat names the file, the function, what goes in and what comes out. The body of the second says that it comes after the first and needs `<function> from <file>`. Two tickets never write the same file. One file, or one that is useless without the other: one ticket.

**A kind of its own.** A bug, a change, a retest, a review, a release: open the one form you need, and only when you issue such a ticket: `bug.md` (or `change.md`, `retest.md`, `review.md`, `release.md`).

## Steps
1. Read the owner's words for facts, as above. Ask once, and go on with the rest.
2. Decide on one ticket or two, and name the file each delivers.
3. Take the uat lines for this kind of work from the list below, with the values of this job in them. Three to six lines.
4. Issue. Say in the ticket what stays as it is, and name there the one skill the work needs. The room reads that one and does not have to choose.

## Check
| Work | Lines that catch its usual mistakes |
|---|---|
| a number or a rule | `run <command with real input>, see <the exact result>` · `the edges, the smallest, the largest, nothing, a word where a number belongs: a result or a sentence that says what is wrong` |
| a screen, a page or a form | `each fact of the ticket stands in the file word for word, and no other fact` · `each field says what belongs in it, and what happens when nothing is typed` · `no address outside the folder in the source` |
| a change | `only <files> differ from before` · `the old test passes before and after` |
| going online (a ticket for DVO) | `the reviewed commit is there: git log -1 in <folder>` · `the way back stands on the ticket as one whole command` · `the owner's yes stands on the ticket before production` |

A line that says "looks good", "works" or "is on a phone" cannot be checked in a chat. What only eyes on a screen can tell is no uat line: tell the owner in the end that nobody has seen it yet.
