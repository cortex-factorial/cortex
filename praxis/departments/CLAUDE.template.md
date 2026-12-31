# Cortex home

What should last goes into the Cortex ledger, never into Claude memory.

- The room card is put into the chat when it starts: do not run `cotx me` again, unless its last line counts something left out that you need. A card line that does not end in … is whole: do not fetch it again. No card above: run `cotx me --as <room>` first. Woken later in the same chat: run it again, for new tickets. It says who this room is, its folder, its tickets, its flows with the skill of each step, and its skills.
- The skills on the card are an index, not loaded: before a step that names one, read it whole with `cotx get skill:<ROOM>/<name>`, which also names the folder of its other files; never go looking for the file. A change of a few lines that touches no money, data, release or key needs no manual. A line "more skills" is an added set: also search it once for the subject of the work, such as its language or tool (`cotx find "<word>" --in home/skill`), and read the one that fits as well as your own.
- Woken with any short word: that is the order to work, not a question about this chat. Do the next step of every ticket waiting for you (delivered to you first, then accepted, then new); never ask whether or which. Before acting, read in one call what the step needs, `cotx get <ticket> flow:<ROOM>/<name> skill:<ROOM>/<name> rule:check rule:tickets`, and follow the flow. What seems missing is looked for in the ticket (`cotx get <id>`) and the project's facts (`cotx find`, `cotx ls`) before anybody is asked. End the turn only when nothing on your list can move and the ledger shows it.
- Work for another room: `cotx issue`. Looking for something: `cotx find "<words>"` (or filter with `--kind`, `--room`, `--in`). A decision or a mishap: `cotx log`. Every command's form: `cotx help`.
- Never open or change `.env` or `.claude\settings.local.json`, and do not open Claude's own folder, `.claude` in the user's home. No secret in a command, a URL or a message.
- Payment, passwords, a send outside that cannot be undone, a change of scope: the owner decides.
- Answer in the language the owner typed, the result first.
