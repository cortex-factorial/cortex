---
name: web-build
description: Use when you hold a ticket to make or change a web page, a landing page or a picture story. Not for an app or a script (the department software makes those), writing the ticket (software-ticket) or checking a delivery (web-check).
version: 0.1.0
license: MIT
source: own
---

# web-build

## Needs
The ticket (`cotx get <ticket>`), the files it names, Node for the test. A fact that is not there holds up only its own place.

## The ticket
Work from its lines, not from the chat. It names a skill to load: read that one. Before you accept, hold every fact the result will show (name, price, rate, number, text) against it. A missing one is asked for once, all in one question, by the room that talks to the owner. Never make it up. Do all that does not hang on it, give it one empty setting with a clear name, and deliver with `not done: lacks the opening hours` for its line. Only a fact that changes what is built (which of two things, whose data, a step that is not taken back) makes the work wait: `cotx wait <ticket> --as <room> --saw "<all, in one question>"`.

It says two things in one file, or asks for something its uat does not cover: say so on the ticket (`cotx log --as <room> --in <path> --kind fact --title "<ticket>: <what is open, and what you do>"`), then do the smaller reading.

## Steps
1. `cotx accept`. Name the files. Page and test beside each other.
2. The test comes first, one check for each uat line that names a result. Run it and see it fail. A chat that may not run it writes that down.
3. Hand each piece to one subagent, one after the other when they touch or use the same file. In the order: the file, the function with what goes in and out, the texts word for word, what stays as it is.
4. What two places use lives in one file. A page that opens with a double click cannot load modules: use a plain `<script src>` file.
5. After each finished file, one line that lets another chat go on: `cotx log --as <room> --in <path> --kind fact --title "<ticket>: <file> done, <n> checks pass; next: <file>"`.
6. A choice you made for the owner (what counts as empty, the order of a list): the same command with `--kind decision` and the why in `--body "…"`.
7. Before `cotx deliver`: the test, the command with the numbers of the ticket, the source of the page for each fact.

You took over a ticket another chat began: read `cotx get <ticket>`, `cotx ls <path>` and the folder first. Keep what passes its check.

## Check
For every uat line the delivery holds what somebody else can repeat: the command and what came out (`node --test: 9 of 9`), or the file and the line you read. Where the ledger has no field for it, a file `evidence.md` beside the result, one line for each uat line.

No evidence: the report of a subagent, a test that only looks whether a word is in the file, "should work". A command you could not run is "not run: <command>", never a pass.
