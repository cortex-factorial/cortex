# Which place, which rights

Read the page named here before you send the user there: hosts move their buttons.

## Short-lived sign-in first (OIDC)
The workflow shows GitHub's proof of who it is, and the host gives it a token that lasts minutes. No value to place, to leak or to replace. The job needs `permissions: id-token: write` besides what it had.

The host must be told **which** workflow it trusts: this repository, and also the branch or the environment. A rule that trusts the repository alone trusts every branch of it. Repositories made after 15 July 2026 have the numbers of owner and repository in the `sub` claim: copy the form from GitHub's page, not from an old guide.

| Host | Short-lived sign-in from GitHub Actions |
|---|---|
| Vercel | Yes. Team *Settings > Build and Deployment > OIDC Policies*, a policy for Vercel CLI: this repository, this branch, this project, only the commands needed. The step is `vercel/authenticate-cli-action`. Team and project number are variables, not secrets |
| AWS, Azure, Google Cloud | Yes, GitHub has a page for each |
| Cloudflare | Not in its guide for GitHub Actions, which uses an API token. Look again before you say no: this may change |

It has an entry in the ledger too: `original: none, short-lived sign-in`, with the policy as its place.

## A token, when there is no other way
| Host | Where it is made | Narrow means |
|---|---|---|
| Cloudflare Workers | *Account API tokens > Create Token* | the policy *Edit Cloudflare Workers*, only this account, an end date |
| Cloudflare Pages | the same page | *Account, Cloudflare Pages, Edit*, only this account, an end date |
| Vercel, when OIDC does not work | *Account Tokens* | scope: the one project, not *Full Account*; an end date |
| GitHub, for another repository | *Fine-grained personal access token* | only that repository, one permission, an end date |

An account token of Cloudflare hangs on the account and not on a person, so it goes on when somebody leaves. Never a login password, never the key of a whole account. A number of a project or an account is no secret: tab *Variables*, read as `vars.NAME`.

## Repository or environment on GitHub
| Repository | Place | What stops a release nobody ordered |
|---|---|---|
| Public, any plan | Environment `production` | Required reviewer: the user. Only the main branch |
| Private, Enterprise | Environment `production` | The same |
| Private, Pro or Team | Environment `production` | Only the main branch. No required reviewer on these plans: the workflow starts by hand only (`workflow_dispatch`) |
| Private, Free | Repository secret, if the page offers *New repository secret* there. If it does not, stop and tell the user | No environments on this plan. The workflow starts by hand only |

- Whoever may write to the repository can get at its repository secrets. Tell the user.
- A public repository that is made private on Free: its environment secrets and rules are ignored from then on.
- Administrators can pass over the rules by default. Where the box is offered, clear *Allow administrators to bypass configured protection rules*.
- One owner alone leaves *Prevent self-review* off, or nobody can approve.

## Keys the app needs while it runs
They go to the host, because GitHub is not there when a visitor opens the page. The user types them there; the entry names the host as the place.

- **Vercel**: *Environment Variables*, type **Secret** (cannot be read again after saving), the right environment. A change counts from the next deployment on; old deployments keep the old value.
- **Cloudflare Workers**: the Worker, *Settings > Variables and Secrets > Add*, type **Secret**, then *Deploy*. Never under `vars` in the settings file of Wrangler.

What ends up in the page itself is public: look at the prefix of the framework (`NEXT_PUBLIC_` and the like) before you name a key.

## First deployment on Vercel
The first deployment of a new project counts as production, also without `--prod`. It is no test run.
