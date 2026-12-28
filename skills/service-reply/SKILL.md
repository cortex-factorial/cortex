---
name: service-reply
description: Use when SVC writes words a customer will read, such as a question back, an answer, "fixed", "not a fault" or "noted". Patterns for each case. Not for the ticket to another room (service-handoff).
version: 0.1.0
license: MIT
source: own
---

# service-reply

## Needs
The customer's own words, and for "fixed" the closed ticket. The rule `cotx get rule:SVC/customer-words` holds here too: two to four short sentences, in the customer's language.

## The order
1. **What it means for them.** The answer first, not the story.
2. **What they do now.** One thing, with the place or button named as they see it.
3. **What still waits**, if anything does.
4. **Where to write** if it does not work.

Say sorry once, only where something went wrong for them, and never for how they used it.

## Patterns
Take the shape and use the words of this case. What stands before the colon is for this home, what comes after it is for the customer.

| Case | `--saw` | Words for the customer |
|---|---|---|
| something is missing | `question: …` | "Sorry about the trouble. So that we look in the right place: on which day did you last see this order, and was it on the phone or the computer?" |
| fixed and out | `fixed in <version> (ticket <number>; not looked at: <what>): …` | "Sorry, the total on your invoice was wrong. It is right now: open the invoice again and you will see it. If it still looks wrong, write to us here." |
| fixed, and they lost something | the same | "It works again. The two notes from Monday could not be brought back, so please write them again. We are sorry about that." |
| not a fault | `not a fault: …` | "The report shows only paid orders, so yours will appear after the payment. To see it now, choose 'All orders' at the top." |
| a question | `answer: …` | "Yes, you can. Open 'My account' and choose 'Change address'." |
| nobody knows | `answer: …` | "We do not know that yet, and we do not want to guess. We write here when we do." |
| a wish, a complaint, money, a date | `noted: …` | "Thank you, we have written it down and passed it on. We cannot promise anything yet." |

## An angry customer
Name what happened to them in one sentence, without "but" and without "misunderstanding". Then the same order as above. No answer to an insult, no defence, no blame on another person or room.

## One question back
Ask for everything in one go, at most three things, each one they can answer without knowing the system. Never "please send the logs". Say what it is for. Never ask for a password, a card number or an identity number.

## Check
Read it as the customer, who knows nothing else:
- Would they know what to do next? Is there a word they would have to look up?
- Every fact in it stands on a closed ticket or was seen by you. No date, discount or promise the owner has not given.
- No cause, code, test, ticket number, room or other customer.
- Something they lost, or must do again, is said and not hidden.
