# A workflow file that does not leak

A workflow runs with the keys of the repository. The same holds for `.gitlab-ci.yml` and the file of a build server: the list below is read with their words. A change of one line can send them away, and the change looks harmless. So:

1. The change stands alone in its commit.
2. Somebody other than its maker reads the diff against the list below: SWD, a reviewer or a subagent.
3. The user sees the diff before the push.

## The list
| Look for | It should be |
|---|---|
| `on:` | A release: `workflow_dispatch`, or a push to the main branch where the environment has a required reviewer. The file has to be on the default branch before *Run workflow* shows up |
| `pull_request_target`, `workflow_run`, `issue_comment` | Not there. They run with the keys of the repository; one of them that fetches and runs the code of a pull request gives the keys to a stranger. Use `pull_request`, which gets no secrets for a fork |
| `permissions:` | There, at the top, `contents: read`. More only in the job that needs it. What is not named is then `none` |
| `uses:` from outside | The full commit, with the version behind it as a comment. A tag can be moved. Better still: GitHub's lockfile (`.github/workflows/actions.lock`, made with `gh actions-lock`), which also covers what the actions use themselves |
| `${{ secrets.… }}` | Only in the step that needs it, not in `env:` of the job. Never inside `run:`, never as an option of a command |
| `${{ github.event.… }}`, a title, a branch name, a comment | Never inside `run:`. First into `env:`, then `"$NAME"` |
| `echo`, `env`, `printenv`, `set -x`, `curl` to an address you do not know | Gone. GitHub hides a value in the log, but not one that was changed (encoded, cut in pieces) |
| `environment:` | `production` in the job that releases, so that its rules hold |
| Artifacts and caches | No `.env`, no login file in them |

## An example
Take the form, not the versions. `<full commit>`: the commit of the version you read, from the repository of the action itself and not from a fork.

```yaml
name: Release
on:
  workflow_dispatch:
permissions:
  contents: read
jobs:
  release:
    runs-on: ubuntu-latest
    timeout-minutes: 15
    environment: production
    steps:
      - uses: actions/checkout@<full commit> # <version>
      - uses: cloudflare/wrangler-action@<full commit> # <version>
        with:
          apiToken: ${{ secrets.CLOUDFLARE_API_TOKEN }}
          accountId: ${{ vars.CLOUDFLARE_ACCOUNT_ID }}
```

On a private repository of the plan Free leave out `environment:`: there it protects nothing.

## Reading a run
On the page *Actions* of the repository, or `gh run list` and `gh run view <number>` when `gh` is signed in and the user allows it. Say the number, the commit and the result of each job. Green says that the jobs ended, not that the site works: open the site, reading only.

Read a log only for the step that failed. Something in it looks like a key: `leaked.md`.

## The way back, before the release
On the ticket: what is live now, the one command or click that brings it back, and what it does not bring back.

- Vercel: *Instant Rollback* on the overview page of the project. On the plan Hobby only to the deployment before this one. Variables stay as they were in that build.
- Cloudflare Workers: *Deployments*, the three dots at a version, *Rollback*. Databases and other things the Worker uses do not go back.
