# The same on GitLab

| GitHub | GitLab |
|---|---|
| *Settings > Secrets and variables > Actions* | the project, *Settings > CI/CD > Variables > Add variable* (role Maintainer) |
| count on not seeing the value again | choose **Masked and hidden**. *Visible* and *Masked* can be read again on that page. It can only be chosen when the variable is made, not later |
| environment secret | *Environments*: name `production`, not *All* |
| only the main branch | tick **Protect variable**: only protected branches and tags get it. The main branch has to be protected |
| `${{ secrets.NAME }}` | `$NAME` in the job |
| a required reviewer | protected environments with approval: Premium and Ultimate. Otherwise `when: manual`, and the user presses |
| OIDC, `id-token: write` | `id_tokens:` in the job, on every plan |

A masked value is one line, without spaces, at least 8 characters. Masking hides it in the log only as it is, not when it was changed.

Keys stand in no `.gitlab-ci.yml`. Read every change of that file before a pipeline runs, above all one from a fork: a line there can send the variables away.

The entry in the ledger is the same, with `GitLab <group>/<project>, variable <NAME>, environment production` as the place.
