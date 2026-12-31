# Tools

Cortex has no connection of its own. A room uses what Claude Code has: files on the machine, programs, and connectors the owner adds.

| Need | Ask first |
|---|---|
| Mail, calendar | read only, or drafts too? Who presses send? |
| Shared files | which folder, and who else sees it? |
| Task board | the department `bridge`: which board, which list, who may write? |
| Accounting program | is there an export? Reading an export comes before a connection |
| Code host, build and release | which repository, who may merge, who says yes to production? |
| Database | a copy or a read-only account; never the live one with write access |
| Team chat | what may leave the house? |

For each tool, in this order:

1. The owner adds it in Claude Code and signs in. A room types no password.
2. The smallest right that does the job: read before write, one folder before all.
3. Proof: a room reads one real thing and names it. Then write it into `tool.json`.
4. One line: what happens when it is down.

Not needed for the first job: leave it out. Nothing to connect at all: write that line in `harness.md`, read one real file of the client and name it. The step is not skipped.
