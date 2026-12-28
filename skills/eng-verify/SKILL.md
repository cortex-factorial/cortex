---
name: eng-verify
description: Use when a commit of a project is to be proven before it is checked or delivered, the step verify of the flows build and fix. Compile, lint or static analysis and every test. Not for setting up a check, and not for judging a delivery (software-review).
version: 0.2.0
license: MIT
source: own
---

# eng-verify

## Needs
The ticket, the exact commit, the newest main branch, and the project's own tools, already installed. Install none.

## The ticket
The files the ticket names are yours. A complaint about any other file is reported, never repaired. Work that writes a check script, sets up a linter or cleans the whole folder is a ticket of its own.

## Steps
1. Make a clean folder of your own under the temp folder. There, combine the commit with the newest main branch. Several rooms may work on one machine: use only your folder, end only processes you started.
2. Find the project's one command for this (often `scripts/verify.sh` or a CI script) and run it. It has no lint in it: run the project's lint too.
3. No such command: run the project's own commands one by one (`package.json` scripts, `Makefile`, `justfile`, the settings of its tools, what its automatic checks run): compile or type check, lint or static analysis, every test. Name on the ticket each one that is missing. Never write such a script unasked.
4. Lint only in the form that changes nothing, never `--fix` or `--write` over the folder. No comment that switches a rule off without saying why on the ticket.
5. A failure your change brought: back to the change, then verify again from step 1. One that main has without your change: count it, leave it, say so.

## Check
On the ticket (`cotx log --as <room> --in <project> --kind fact`, or in `cotx deliver --saw`): each command, the commit and the main it was combined with, exit code, and how many passed, failed and were skipped. A changed commit: this evidence is void. A chat that may not run it writes `not run: <command>`, never a pass.
