---
name: web-check
description: Use when a delivered page, app or script comes back to you to check, before cotx check or cotx reject. Not for your own work before deliver or for making the change.
version: 0.1.0
license: MIT
source: own
---

# web-check

## Needs
The ticket, the delivered files, permission to run the test. No permission to run: read the test, and write "not run" for its line.

## The ticket
Judge by its uat lines and the owner's words above them. A fault that no line covers still counts when the owner's words cover it.

## Steps
1. Read the owner's words again before the delivery.
2. Open every delivered file. Do each uat line as it is written: run its command yourself, read its text in the source.
3. Try one input the ticket does not name. The smallest, the largest, nothing at all.
4. Look for values that no ticket and no file gave: numbers, names, addresses in the texts.
5. Two places that show the same thing: give both the same input. Two copies of one rule in two files is a fault to come; say so.
6. All lines hold: `cotx check`, with what you saw for each. One does not: `cotx reject`, all lines, the failed one with the input, what came out and what should have.

## Check
A verdict names what you opened or ran and what you saw: `pass ran node count.js a.txt: 12 words, exit 0`. "As reported" is no verdict.

You repair nothing, not even one character: the room that made it does, and the ledger keeps both rounds. Say in the end what nobody has seen: the page on a real screen.
