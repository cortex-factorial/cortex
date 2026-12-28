---
name: orc-order
description: "Use when ORC hands work to a subagent or writes a ticket to another room: an order that can be read in one way only."
---

# An order read one way

## To a subagent

It knows nothing but the order. Read what it needs first and make every choice yourself. Five parts, nothing else:

```
Files: <full path: read | change | new>, one a line
There now: <the lines and values that count, copied in>
Do: 1. <one action, with the exact text, name or number> 2. ...
Do not touch: <files, lines, values>
Result: <file, format, names, signatures, texts, numbers>
```

- Not in an order: "as needed", "properly", "if necessary", "etc.", "or".
- A small piece: one line each part. Free text (a letter, a page): the facts, the parts in order, the tone, the length; the sentences are its own.

A ticket to another room is an order too: `ticket.md` beside this file.

## Put this at the end of every order
Do what the order says and nothing beside it. Something does not fit (a file that is not there, other text than the order quotes, a line with two readings): change nothing more and report that line, never guess. For code, write the test of an item first, then the code that makes it pass. If you cannot run it here, say "not run", never "passes". ORC checks the result. Answer in these lines only: `done: <file>` for each file · `does not fit: none`, or the line of the order and what is there instead.
