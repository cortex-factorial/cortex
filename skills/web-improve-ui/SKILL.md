---
name: web-improve-ui
description: Use when a ticket asks to review or tidy up the look of something that is there, without changing what it is. Not for a new look (web-frontend-design), for motion only (web-review-animations) or for making the change.
version: 0.1.0
license: MIT
source: github.com/ibelick/skills @ 301548b627b2, shortened, with our part in front
---

# improve-ui

## Needs
The source of the page, and what governs its look: tokens, variables, shared parts, a design note.

## The ticket
It names one page or one group of pages, and says that this is a review: the delivered file is a list of findings. A change is a ticket of its own, one for each finding the owner picks.

## Steps
1. Take the page the ticket names. It names none: the one most used, and say which.
2. Find what governs it, then what breaks that rule.
3. Try to prove each finding wrong. Keep what stands, three at most.
4. Deliver the table: problem, evidence with file and line, the one change, how sure.

## Check
Every finding has a file and a line that somebody can open, and the rule it breaks. No file of the project is changed. "Nothing found" is a result.

More, in the words of the source: `references/source.md`.
