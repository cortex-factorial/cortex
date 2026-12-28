---
name: software-review
description: Use when work a developer or tester delivered comes back to you to accept or send back, when a check turns up something the ticket did not ask for, when a fix has failed twice, or just before you hand out a ticket. Not for your own work before deliver (eng-verify).
version: 0.1.0
license: MIT
source: own
---

# software-review

Others do the work; you (SWL) decide whether it is done. "Done" in a report is a claim. What you opened and saw is evidence.

**Ticket**: one written job with a list of checks, its uat lines. **Requester**: whoever gave you your own ticket and decides its scope. **Maker**: the Developer (SWD) or Tester (SWT).

## 1. Before you hand out a ticket

1. One problem, one ticket.
2. Write what is seen now, what should be seen, what must not be touched, and checks a stranger can answer yes or no (`cotx issue`, skill software-ticket).
3. For a bug, ask for a test that fails on the old code and passes on the new.
4. Make sure it can be finished today: login, test data, the right version running.
5. If two tickets meet (a server and an app), settle in writing what passes between them, and leave it alone while both are working.
6. If two tickets touch the same file, give them an order.

## 2. When work comes back

1. `cotx get <ticket>`: read the ticket again, before the report.
2. Open the result yourself: the change, the page, the test output. Note what you saw for each check.
3. Have someone who did not write it read it. In round 1 they look for the whole family of a fault: every way in, every file type, every place that uses the changed value.
4. Confirm that the tests ran on this version and fail without the change.
5. Decide with the table. Give all findings in one go: `cotx check` or `cotx reject`, with `--saw`.

## 3. Decide: four ways, or wait

| What you found | Way |
|---|---|
| A check in the ticket is not met | **Send back** |
| This change makes money wrong, loses data, shows it to the wrong person, gives a right too many, or crashes for a user | **Send back** |
| The change broke something that worked | **Send back** |
| A claim without proof, such as a test that never ran | **Send back**, for the proof only |
| It does not combine with the main version | **Send back**, for that only. If others moved the main version, it does not count towards the two |
| Naming, wording, tidiness, a tiny risk | **Note** it and pass |
| A fault that was there before, or a good idea | **New ticket**: propose it, and pass this one |
| Two send-backs used, and a fault that would be sent back is still there | **Stop** |
| Something outside is missing: a login, data, another ticket | *Wait*. Not a send-back |
| Your own instruction was wrong or has changed | Correct the ticket, then *wait* for the new delivery. Does not count |

A send-back names the check, what you saw and where, what would make it pass, and what is already accepted. Write the reason in the ticket, for every round.

**New ticket.** Never add checks to a running ticket. Judge it on its original checks and attach the proposal: what, who is hurt, rough size. Pass on what the maker proposes in the same way. The requester chooses do, later or drop, after the ordered work is out: proposals go up as one list in the delivery of that work, never as a ticket that runs beside it. Tell them of a serious fault at once, as an incident row, and in the question that asks for the release if the release makes it worse. Contracts, money and what customers see are the owner's to decide.

## 4. Rounds, and when to stop

- **Round 2:** one reader looks only at what was mended: is it fixed, did it break anything?
- **After two send-backs, one delivery is left.** For it, change the order, not the maker: a smaller piece, more copied in, the open choice made. If a fault that would be sent back is still there, reject it and **stop**: the third rejection. The ticket has not passed and must not be merged. Do not ask for a third patch; the way of working must change.

Tell the requester which check, what is still wrong, what was tried, and the choices: look for the cause again, another person, a stronger model, undo the change, a smaller scope. Say which you would take. If every round finds a new hole of the same kind, close off the whole kind.

## 5. When it is finished

- Every check has an answer with what you saw.
- It was tried where users meet it, on the version you accepted. If the version changed, look again.
- Notes and proposals are handed over.

A test ticket is finished when every check has a result, even a bad one. A review ticket is finished when the faults are found, even if the code fails.

## Example

A bakery's order form must refuse broken pictures. Round 1: a cut-off picture gets through; send back. Round 2: a renamed text file gets through; send back. Third delivery: a damaged animation gets through. **Stop**: "Each patch blocks one kind. Choices: open every picture fully before accepting it, or accept one format only. I would take the first." On the way, the reader saw that the form also forgets the phone number, and always has. **New ticket**, proposed; it plays no part in this verdict.
