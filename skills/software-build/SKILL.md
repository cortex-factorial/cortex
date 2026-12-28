---
name: software-build
description: Use when you hold a ticket to fix or build something in a codebase, are about to report work as finished, find a problem the ticket did not ask about, or your work is sent back. Not for writing the ticket (software-ticket) or judging a delivery (software-review).
version: 0.1.0
license: MIT
source: own
---

# software-build

You (SWD) change the code; whether it is done is decided by who gave you the ticket, the lead (SWL). Your report is a claim, so hand over what they can open and see.

**Ticket**: one written job with a list of checks, its uat lines. **Lead**: decides its scope. **Send back**: `cotx reject`, your work returned as not passed.

## 1. Take the ticket

1. `cotx get <ticket>`. Read the task, the checks and what must not be touched. `cotx accept`, and say when you expect to deliver.
2. Look now for what you will need: access, test data, the other side of an interface. If it is missing, say you are **waiting**, and for what: `cotx wait <ticket> --as SWD --saw "<what is missing>"`. That is not a send-back.
3. If the ticket contradicts itself or the code, ask before writing, the same way. Never pick a meaning silently.
4. If two jobs meet (a server and an app), get what passes between them settled in writing first.

A fact the result will show (a name, price, rate, number or text) comes from the ticket or a file and is never made up: its place stays one empty setting with a clear name, and you deliver `not done: lacks <fact>` for its line.

## 2. Read the code

1. Read the README and the conventions of the repository. Start from the latest main version, on a branch for this ticket only.
2. Find the cause, not just the place where it shows.
3. Search every caller and every other way in to what you will change. Read what already touches the same data, logging included.
4. See what it does today, so that you keep what already works.

## 3. Mend

- Make the smallest change that meets every check. No tidying or extras.
- If the fault is "something bad gets through", do not block the one example. Say what is allowed and refuse the rest.
- Secrets and personal data stay out of answers, logs, files and reports. Read code by names you chose from the list of files, never all of them in one command; of a file that may hold a password (admin, user, account, login, .env) only the field names.
- A change in what customers see, what money does or what another team relies on is the owner's decision. Ask the lead.

So that another chat can go on, leave a note after each finished part: `cotx log --as SWD --in <project> --kind fact --title "<ticket>: <file> done; next: <file>"`.

## 4. Prove it

1. Write the test first. Run it on the old code: it must fail, for the reason in the ticket.
2. Mend, and run it again: it must pass.
3. Run the whole set of checks on the exact version you will hand over. If main has moved, combine and run again (skill eng-verify).
4. A test that did not run proves nothing. Say what you could not try.

## 5. Deliver

Before you hand over, read your own diff as a stranger would:

- no stray files, logs, machine paths or garbled characters;
- title, author and description follow the project's rules; run its checking script if there is one;
- every sentence in the description is something you saw yourself.

Then report in `cotx deliver --saw`: branch and commit; what changed; test failed before and passed after; how many tests ran, failed and were skipped; what was not done. Do not merge: the room DVO does.

## 6. Something outside the ticket

Do not mend it in this change, however small. Attach a proposal to your delivery: what you saw, where, who is hurt, rough size. The lead takes it from there, up to whoever decides: do, later or drop. "Do" is a **new ticket**. A serious fault (money, data, access, a crash) goes to them at once, as an incident row (`cotx log --kind incident`); the ordered work goes on.

## 7. When it is sent back

1. Read which check failed, what was seen, and what is already accepted.
2. Reproduce it with a failing test.
3. Mend only what is named, with no new behaviour. If it is one example of a kind, close the kind, and look for its siblings before you deliver again.
4. Run everything again and report as before.

If main moved because of others, or the lead changed the instruction, mend it, but it does not count as a send-back.

**After two send-backs, one delivery is left.** If a fault that would be sent back is still there, **stop**: no third patch. Write what is still wrong, what you tried, and the choices (look for the cause again, another person, a stronger model, undo the change, a smaller scope), with the one you would take.

## Example

A bakery's order form must refuse broken pictures. You write a test with a cut-off picture; it fails on the old code. Rather than checking for that one damage, you make the form open every picture fully and refuse whatever will not open, then test a renamed text file and a damaged animation too. You deliver with the counts. On the way you saw that the form forgets the phone number. You do not mend it; you propose it: "Phone number is lost on every order; small."
