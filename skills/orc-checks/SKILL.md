---
name: orc-checks
description: "Use when ORC plans a ticket or checks a result: one check for every uat item that would catch a wrong result, written as one plan line."
---

# Checks that catch something

Know what a pass looks like before anyone starts. A check you cannot state now cannot be made later.

## The plan line

```
<piece>; uat 1: open price.html, see latte 65, red: the page says 60; uat 2: run node price.test.js, see 3 of 3 pass, red not seen
```

- A piece is one result a subagent can hand over. More pieces: `<piece 2>; after piece 1: needs addToCart(id, qty) from shop/cart.js; uat 3: ...`. No "after" means they may run at once; two that change or add lines in one file run one after the other.
- One entry for each uat item: what is opened or run, `see` what, then one of `red: <what is wrong today>` · `passes today` (say what must not break) · `red not seen`. A file that is not there yet: `red: no such file`.

## Three gates

| Gate | The question |
|---|---|
| Can be checked | what is opened, and what is seen? |
| Can fail today | would it pass before any work was done? |
| Complete | how could the result be wrong while every item passes? Add that item |

- An item about quality is turned into something counted or read: "12 rows, as many as in the source".
- Text the owner gave (names, prices, dates) always gets a check of its own.
- The project has a lint or test command: one more check. Install none.
- Something for people outside also gets: it carries no mark of the house or of its tools.
- 3 to 7 items for a ticket to a room.

| Weak | Catches something |
|---|---|
| the cards are in order | the number of cards equals the number in the source file |
| the details are complete | every card has steps to reproduce and at least one picture |
| it was tested | the result file has one row for each card, each pass or fail |

Ideas rewritten in our own words from obra/superpowers (MIT), wshobson/agents (MIT) and anthropics/skills.
