---
name: devops-place-key
description: Use when the user says "set a key" or "connect", when a workflow needs a key, token or password, when one is replaced or withdrawn, and before a step that needs a sign-in (git, cloud, mail). The user signs in and places the value; this chat never sees it.
version: 0.1.0
license: MIT
source: own
---

# devops-place-key

**You handle the name of a key, never its value.** Do not ask for the value, read it, print it, test it or store it. It turns up in this chat, a file you can see, a log, a picture or a command: stop and read `references/leaked.md`.

## First
A step needs a tool or a sign-in (`gh`, a push, a run, a deploy): five checks, one missing thing at a time, `references/access.md`. The slots [mail], [git], [cloud] and the first talk: `references/connections.md`. Below, GitHub stands for the slot [git].

## Needs
The repository, public or private, its plan (Free, Pro, Team, Enterprise), the host, what the key is for. What the ledger knows: `cotx find "<NAME>"`, `cotx find "Key" --in <project>`. Ask for what is missing in one question.

## The ticket
Placing a key is one ticket, a release is another. `<project>` is the project of your ticket.

## Does it belong on GitHub?
| What it is for | Where it goes |
|---|---|
| The workflow signs in to a host with short-lived sign-in (OIDC): Vercel, AWS, Azure, Google Cloud | **No key**: `references/where.md` |
| The workflow works on its own repository | No key: `GITHUB_TOKEN` is there |
| The workflow signs in to a host that wants a token, such as Cloudflare | A GitHub Actions secret |
| The app needs it while it runs: database, mail, payment | The host, not GitHub: `references/where.md` |
| A program on this computer needs it | Not GitHub, whose secrets are there for workflows only: way B |

GitLab: `references/gitlab.md`. Which rights, which page, environment or repository: `references/where.md`.

## Steps

### 1. Answer in this form
> **Key**: `<NAME>`
> **For**: <what stops without it>
> **May do**: <the one right>, only for <the one project>, until <date>
> **Make it here**: <page of the host, and the button>
> **It will live**: <each place>
> **Original**: your password manager, entry *<name>*
>
> **A**: you paste it on GitHub yourself. For one key that only the deploy needs.
> **B**: I prepare a file with the names, you fill it in. For several keys, or one that a program on this computer needs.
> I would take <A or B>, because <why>. Answer A or B.

Name: capitals, digits and `_`, no digit and no `GITHUB_` in front. End: 90 days or less unless the user wants otherwise.

### 2. Way A
> 1. Make the token on the page above. It is shown once: save it in your password manager first. Count on not seeing it again, on GitHub either.
> 2. On github.com open the repository, *Settings > Secrets and variables > Actions > New repository secret*. (With an environment: *Settings > Environments > production*, there *Environment secrets*.)
> 3. *Name*: `<NAME>`. Paste the value into the field for it there and nowhere else. *Add secret*.
> 4. Write to me only **done**. Not the value, no picture of the page.

Do not open that page with a browser tool while the user is at it.

### 2. Way B
Read `references/key-file.md` before you do anything. In short: the deny rule comes first, because it is not yet proven in a real chat that the file never comes back into it; git must ignore the file before it exists; a small script makes it and later says `filled` or `empty`, nothing else; you never open it.

### 3. Confirm by name
The user says which name stands in the list now. Or, when `gh` is signed in and the user allows it: `gh secret list --repo <owner>/<repository>` (`--env production` for an environment). It shows names, no values. You never run `gh secret set` or `gh auth token`.

### 4. Write the entry, at once and without being asked
It names **every** place the key is laid and where the original is, by name only:

```
cotx log --as <your room> --in <project> --kind fact --title "Key <NAME> <what it may do> · ends <date> · laid in <n> places · original: password manager of the user" --body "places: 1 GitHub <owner>/<repository>, environment production, used by <workflow file>; 2 host: none; 3 this computer: none. original: password manager of the user, entry <its name>. made at: <page>, by <who>, on <date>"
cotx log --as <your room> --in <project> --kind fact --title "Key <NAME> placed: GitHub <owner>/<repository>, environment production" --body "ticket <ticket>"
```

Ask once whether it also lies on the host or on this computer. `none` means asked and none; `unknown` means nobody could say.

### 5. Name it in the workflow
As `${{ secrets.NAME }}`, only in the step that uses it. Before the commit: `references/workflow.md`. Every change to a workflow file can send keys away, also a small one.

### 6. Test run
It signs in or puts up a preview, nothing live. The user pushes or presses *Run workflow*, you read the result of each job. A misspelled name arrives empty: compare names first. The real release is another ticket and needs the owner's word on it.

## Replace or withdraw
1. Read the entry: `cotx find "Key <NAME>" --in <project>`, then `cotx get <id>` of the newest. Ask for a place it does not name, and add it.
2. The user makes the new key, as narrow as before.
3. **Go through every place in the entry, one after the other**: the user puts the new value in under the same name, you confirm by name and note the place as done. Vercel needs a new deployment after a change.
4. One test for each place, then the user revokes the old key where it was made. **Leaked: revoke first.**
5. Write the entry again (the newest counts, the old one is kept) and one `cotx log` of what was done. A place that is not done stands in it as `old key still here`.

Withdraw: the user revokes the key, then deletes the name in every place. While one is left, the entry stays and names it. None left: one `cotx log` that says so.

## Check
- The name stands in the list of each place, and you say who saw it.
- The entry names all places, the original and the end, and no value.
- `git diff` of what you commit holds `${{ secrets.NAME }}` and no value.
- The test run: number, commit, result of each job.
- Say what nobody has seen: what the token may really do. You know only what the user chose.
