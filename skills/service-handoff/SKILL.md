---
name: service-handoff
description: Use when SVC passes what a customer reported to another room, before cotx issue. What to find out, how to try it yourself, the form of the ticket, and the check when it comes back. Not for words to the customer (service-reply).
version: 0.1.0
license: MIT
source: own
---

# service-handoff

## Needs
The ticket from the bridge, and the product as the customer has it: the same version, on a test account.

The room that gets this cannot ask the customer. What is not on the ticket does not exist for it.

## Find it out
| Fact | Where from | Missing |
|---|---|---|
| what they did, step by step | their words, the picture | ask |
| what they saw, the message word for word | the picture before the text | ask |
| what they expected | often only between the lines | write "taken from: …" |
| version, device, browser | the picture, the product's own page | try the newest, and say so |
| since when, always or sometimes | their words, the ledger | ask, together with the rest |
| who else has it | `cotx find "<words of the fault>"` | write "one report" |

Their explanation of the cause is a hint, not a fact: "customer thinks: …".

## Try it yourself
Do their steps once, change nothing real, send nothing. Not seen: change one thing at a time (their device size, their kind of account, their date), three tries at the most. Then write what you tried. "Not seen" with three tries helps, "works for me" does not.

## The form
```
goal: <what the customer can do again>
steps: 1. … 2. … 3. …
seen: <what appears, the message word for word>
should be: <what they expected, and where that is written, or "taken from: …">
where: <version, device, kind of account>
how often: <always | sometimes, since <day>>; reports: <number, tickets>
tried here: <seen | not seen> on <version>; <what was tried>
work goes on: <no | yes, by …>
customer looks at: <the version or address they will check on>
not known: <…>
```
- An empty line stays, with "not known". Nothing is filled in to look complete.
- The customer appears as "a customer". Name and contact stay in this room. An order number goes along only when the fault cannot be found without it.
- A picture with other people's data in it is described, not passed on.
- Title: what is wrong and where, in ten words: "Invoice total leaves out the last line". Not "Urgent!!" and not the cause you suspect. Only the flow's own URGENT goes first.

## uat
Two or three lines, each one fails on the version the customer has now:
- `steps on the ticket done again on <version>: see <what should be>`
- `the nearest case: <one value beside it, with its result>`
- `what the customer must do again, if anything, stands in the delivery`

## When it comes back
Do the customer's steps, not the developer's. On the version named, where the customer will look. Reject with step, seen and should be, in the same form. A check passes only for what you opened yourself; the rest goes into "not looked at".
