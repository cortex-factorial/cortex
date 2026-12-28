---
name: web-frontend-design
description: Use when a ticket asks for the look of a new page or a new look for an old one, before the first style is written. Not for a page that must follow a design that is there (web-improve-ui) or for what it does.
version: 0.1.0
license: Apache-2.0
source: github.com/anthropics/skills @ 719bc4d77075, shortened, with our part in front
---

# frontend-design

## Needs
What the thing is, who looks at it, its real texts. What is missing and is a fact goes on the ticket as a question; what is taste, you decide.

## The ticket
Colours, type and pictures the owner named are fixed, word for word. The rest is free, and your choice goes on the ticket: `cotx log --as <room> --in <path> --kind decision --title "design <ticket>: <subject; colours; type; layout>" --body "<why this look>"`. The next page of this project follows it.

## Steps
1. Look for a choice made earlier: `cotx find "design" --in <path>`. There is one: follow it, and stop here.
2. Write the plan in four lines: colours, type, layout, the one thing to remember.
3. Hold it against the ticket: would the same plan fit any other business? Change what would.
4. Write the plan on the ticket, then build.

## Check
The file holds only colours and fonts of the plan. Text and ground differ by the ratio of the current WCAG (look it up, name the page and the day). Fields and buttons are reached with the keyboard. Seen on a screen by nobody yet: say so.

More, in the words of the source: `references/source.md`.
