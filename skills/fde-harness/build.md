# Build it

A client gets a department folder of its own. The shipped ones stay as they are: an upgrade replaces them.

1. Make `.cotx/praxis/departments/<client>/`. Take over from the shipped departments only the roles, flows, rules and skills that `harness.md` keeps.
2. A role left out: take its name out of every flow step and of every `parent`, or give the step to another role. The maker and the checker are never the same room.
3. Room IDs are three letters and not used in this home. New folders under `projects/<client>/`.
4. `tool.json` is a list of the tools agreed, for the room card. It connects nothing.
5. A new skill goes to `.cotx/skills/<client>-<name>/SKILL.md`.
6. `cotx init <client>`, then `cotx me --as` each room: every rule and flow of `harness.md` is there, and none it left out.

7. A rule is not a lock. For a file that must not change, a person adds a line to `permissions.deny` in the room's `.claude\settings.json`, such as `"Edit(/<folder>/**)"`, the path starting at the room folder. `cotx init` writes none and a room may be refused there: give the owner the exact line, then try it on a throwaway file. It stops the file tools and the commands Claude Code knows, not a script.

Keys that are in the ledger already do not change with the files: use `cotx set --as ORC`. The form of each file: `docs/make-it-yours.md` in the Cortex repository, or the folder of a shipped department.
