---
name: web-review-animations
description: "Use when a ticket asks to judge motion on a page: transitions, keyframes, things that slide or fade. Not for making it, and not for code without motion."
version: 0.1.0
license: MIT
source: github.com/emilkowalski/skills @ 82d613b20ae1, shortened, with our part in front
---

# review-animations

## Needs
The files with the motion. The values to measure against: `STANDARDS.md`.

## The ticket
Which files. The delivered file is a table of findings and one verdict; the repair is a ticket of its own.

## Steps
1. List every transition and animation with file and line.
2. For each: why it moves, how often it is seen, how long, which properties, what happens with reduced motion.
3. Write the table: before, after, why. Take the values from `STANDARDS.md`.
4. Verdict: sent back or fine, with the one reason that decides.

## Check
Every row has a file and a line. No row without a value for "after". Reduced motion is answered for each thing that moves.

More, in the words of the source: `references/source.md`.
