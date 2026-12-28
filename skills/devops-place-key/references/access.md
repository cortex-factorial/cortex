# Access: five checks before a step that needs one

Before `gh`, a push, a run, a key or a deploy: check in this order, stop at the first thing that is missing, and lead the user through **that one**. After *done* run the same check again. Never two things in one message.

You check, the user signs in. You never run a sign-in, never see a one-time code or a token, and change no account, right or plan.

**Never run**: `gh auth token`, `gh auth status --show-token` (or `-t`), `gh auth login --with-token`, `git credential fill`, `env`, `printenv`, `git remote -v` (an address can hold a token), or open the file with the sign-ins.

Which service: `cotx find "Connection [git]" --in deploy`. Below, the slot [git] with GitHub. Other services: the table at the end.

## 1. Is the tool there?
`gh --version`

Not found: say what it is for, name the source and the command, and **wait for the yes**. No tool is an answer too: way A of the skill needs none.

| System | From GitHub itself (cli.github.com) |
|---|---|
| Windows | `winget install --id GitHub.cli --source winget`, then a new window, not a new tab. The app this chat runs in has to be started again too |
| macOS | `brew install gh` |
| Linux | the lines for your system on the page "Installing gh on Linux" of github.com/cli/cli. They ask for the administrator's password: the user runs them |

## 2. Signed in, and as whom?
`gh auth status --hostname github.com --json hosts --no-refresh`

It names each account: `login`, `active`, `state`, `scopes`, `tokenSource`, when it ends. The token is left out. It always ends with 0, so read `state`. An older `gh` does not know these options: `gh auth status` alone, which shows the token as `gho_****`.

| You see | It means | The user does |
|---|---|---|
| `hosts` is empty | not signed in | the sign-in below |
| `success`, `active: true` | signed in as `login` | nothing, go to 3 |
| another `state` | ended or no longer valid | `gh auth status` in their own terminal: it renews a sign-in that can be renewed, let it finish. No help: the sign-in below |
| `tokenSource` is `GH_TOKEN` or `GITHUB_TOKEN` | a key in the environment goes before every sign-in | say so by name. It has an entry like any key, or it goes |

**The sign-in**, for the user:

> 1. Open a terminal of your own, not this chat, and type `gh auth login`.
> 2. *Where do you use GitHub?* **GitHub.com**
> 3. *Preferred protocol?* **HTTPS**
> 4. *Git credentials / credential helper?* **Yes**, or the line with *recommended*
> 5. *How would you like to authenticate?* **Login with a web browser**
> 6. The terminal shows a one-time code. Press Enter, a page of github.com opens, type the code there yourself. Only a code that your own terminal has just shown, only on github.com.
> 7. Look which account the page names before you allow it.
> 8. Write to me only **done**. Not the code, no picture.

The order of 2 to 5 differs between versions, and a question may be missing.

## 3. The right account for THIS repository?
`gh repo view <owner>/<repository> --json nameWithOwner,isPrivate,isInOrganization,viewerPermission`

Compare `nameWithOwner` with the ticket. Not found: the name is wrong, or this account may not see it; say both.

- Another account is signed in too: the user runs `gh auth switch --hostname github.com --user <name>`. **It switches for every chat and program on this computer**; say so, and offer the way back afterwards.
- The right one is missing: the sign-in above adds it to the others.

## 4. May it do what the step needs?
`viewerPermission` from check 3 is the role, `scopes` from check 2 is what the sign-in passes on. Both must be enough.

| Step | Role | Scope |
|---|---|---|
| Read a repository or a run | `READ` | `repo` for a private one |
| Push, start a workflow, a repository secret | `WRITE` | `repo` |
| Push a change to a workflow file | `WRITE` | also `workflow` |
| An environment and its secrets | `ADMIN`; in a personal repository its owner | `repo` |

- Role too small: the owner of the repository changes it, on *Settings > Collaborators* or in the organization. Name the one role that is needed.
- Scope missing: the user runs `gh auth refresh --hostname github.com --scopes workflow`, and the page asks again.
- **More than is needed**, for example `delete_repo` or `admin:org`: say so. The way back: `gh auth refresh --hostname github.com --remove-scopes <name>`.
- `repo`, `read:org` and `gist` cannot be taken away, and `repo` means every repository of that account. The user does not want that on this computer: `gh auth logout`, and way A on the page.

You see what a role allows, not whether the step will work. A rule of an organization may still refuse it.

## 5. Does the plan allow it?
Ask the user, once: github.com, *Settings > Billing and licensing*, for an organization its own settings. What each plan allows: `where.md`. The plan does not: say so, name what works without it, and do not advise to buy.

## Other services
The same five, with these. All of them only read. The sign-in is the user's, in their own terminal.

| Service | Signed in as | Sign-in | Watch out |
|---|---|---|---|
| GitLab | `glab auth status` | `glab auth login`, browser | Never `--show-token`. On an error it advises a command that prints the token: do not run it |
| Vercel | `vercel whoami --json`: user, mail address, active team, its plan | `vercel login`, browser | Wrong team: the user runs `vercel switch <team>`. The project: `vercel project inspect <name>`. Never `vercel env pull`: it writes values into a file |
| Cloudflare | `wrangler whoami` | `wrangler login`, browser | |
| DigitalOcean | `doctl account get --format Email,Team,Status` | `doctl auth login`, browser | `doctl auth init` wants a token: that is a key, with an entry |
| AWS | `aws sts get-caller-identity` | `aws login`, browser | |

Not installed: the page of the maker, its command for this system, and wait for the yes. Vercel: vercel.com/docs/cli, `npm i -g vercel` (Node.js 22 or later).

## What ends soon
When you open a ticket: `cotx ls deploy`, every page (`--page N`). The title of every entry says when it ends. Name what ends **within 14 days**, first what the ticket needs: *"`<NAME>` ends on <date>. Replace it now, in a ticket of its own?"* Ended already: say it before you begin. An entry without an end: ask once, and write it in. A sign-in that renews itself has `renews itself` there.
