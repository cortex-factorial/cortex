---
name: bridge-card
description: Use when a card on an outside board (Trello, Notion, ClickUp) is read, turned into a ticket or answered, and when a card has to wait for a person. The flows card-in and card-out.
version: 0.1.0
license: MIT
source: own
---

# bridge-card

## Needs
The board and a connector the user already has. Nothing is installed, and no password is asked for.

## The first time on a board
Read the names of its lists. Find out which one holds new cards, which one is work in progress, which one the people outside look at, and which one is done. What the names do not say goes to the owner in one question. Keep the answer: `cotx log --as BRG --in bridge --kind fact --title "lists of the board <name>" --body "new: …; in work: …; people: …; done: …"`. Next time read it, do not ask again.

## Read a card
Title, text, every comment, every attachment, and the dates. A picture is opened, not guessed from its name. Then say to yourself in one line what this person wants. One card with two things in it is still one ticket: number them in the body, SVC takes them apart.

| On the card | What it is |
|---|---|
| something does not work | an issue |
| how do I, where is, when | a question |
| it would be good if, I want my money back, by Friday | the owner's to decide |
| thanks, ok, a thumb | nothing to do, no ticket |
| new words on a card you know | no second ticket: the flow card-out |

Put the kind first in the title of the ticket: `issue: …`, `question: …`, `owner: …`. The body holds the card link, who wrote and when, the words unchanged, and the names of the attachments.

## Write on a card
- One comment for one piece of news. The answer in the first sentence.
- Words for the customer come from SVC. You put them on the card, you do not improve them.
- Short lines. Many boards show no table in a comment: a list instead, or a picture of the table.
- After writing, read the card again. The comment is there once, on the right card, with its line breaks.

| When | What the card says |
|---|---|
| taken | "Thank you, we have it and are looking at it." |
| a question for them | the one question, and what their answer is needed for |
| still in work, and they ask | "We are still on it. We write here as soon as it is ready." No date |
| closed | the words of SVC, then the card moves to done |

## A card that waits for a person
It goes to the list people look at, never to the one for work in progress: nobody looks for their own task there. Its title says what to do: "Please try the new sign-in". One card, one thing to do, one person. When they are done, that card is done, and what comes after it is a new card.

## Check
- Every open card has one ticket, and `cotx find "<card link>"` shows it.
- Nothing on the board that is not for the people there: no ticket number, room, key, or other customer.
- No card was moved to done while its ticket is open.
