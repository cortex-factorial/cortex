# Install, upgrade, back up, move, remove

Checked on Windows 11 with Windows PowerShell 5.1. On Mac and Linux only the tests and the release build have been run, not these steps. Claude Code itself was not running during the check.

## You need

For the zip from the Releases page, only Claude Code and what the skills use. To build it yourself:

- Git and a recent Rust toolchain (checked with 1.101).
- A C compiler, for the bundled SQLite. On Windows: the MSVC build tools.
- Claude Code.
- Whatever your departments' skills use: see [departments.md](departments.md).

## The short way (Windows)

Unzip the whole folder first, then double-click `install.cmd`. A window opens: pick your team, check the folder (it suggests `cortex` in your user folder) and press Install. Untick the box if it should not add Cortex to your Path.

Setting up somebody else's office, as a forward deployed engineer does? Choose "Pick your own" (FDE mode). A second page asks which roles the client needs, which tools they work with, how you will know it works, and where it will run. Tick what you know, or nothing.

Only the assistant and the orchestrator are installed, with a guide for building a harness. Your ticks are saved in `projects/myelin/setup.md`; nothing is connected. Open the chat of the assistant and say "Set up this client": it reads the ticks, asks the rest, recommends a setup with reasons, and has it built when you say yes. This window and its ticks have not been tried with a chat; the path set up by hand has ([KNOWN-ISSUES.md](../KNOWN-ISSUES.md)).

By hand it is `cotx init fde`. Know already which departments you want? Name them instead: `cotx init service web`.

With the zip from the Releases page nothing is built; from a clone of the repository it builds the program first, and needs the tools above. Run it again to update or to add another praxis.

Windows may warn about an unknown publisher: the program is not signed.

For another folder, set `CORTEX_HOME` before you start it.

## Install by hand

In the repository folder:

```powershell
cargo build --release --target-dir target
```

Choose a folder to be your Cortex home. Do not use your user folder itself. Every later command on this page uses `$Cortex`, so set it again in a new window.

```powershell
$Cortex = "$env:USERPROFILE\cortex"
New-Item -ItemType Directory -Force "$Cortex\.cotx" | Out-Null
Copy-Item target\release\cotx.exe "$Cortex\.cotx\"
Copy-Item -Recurse praxis, skills "$Cortex\.cotx\"
```

These copy commands are for a first install. For an existing home see Upgrade.

## PATH

The rooms call `cotx` by name. For the current window:

```powershell
$env:Path = "$Cortex\.cotx;$env:Path"
```

To keep it, add the full path of `.cotx` to the Path variable in "Edit environment variables for your account", then restart your terminal and Claude Code.

## Create the home

A praxis (*prâxis*) is a mini harness for one kind of workplace: its roles, flows, rules and skills. It is named after the Greek word for doing. It is made of departments; a department is rooms, rules, flows and skills.

```powershell
cotx init
cotx init software-house
cotx me --as MAG
```

The first line lists each praxis with its departments, then the departments. The second installs what you name, a praxis or single departments, with `core`, `myelin` and `orc`. The third shows that the ledger answers.

`init` creates the ledger, a folder for each room, an index of the skills and a `CLAUDE.md` at the top of the home. A `CLAUDE.md` that is already there is left as it is; add the lines of `praxis\departments\CLAUDE.template.md` to it yourself. You can run `init` again with more names.

## The two hooks

`init` writes `.claude\settings.json` into each room folder: the two hooks and the list of secret files below. If a different one is there already, also one you have edited, `init` leaves it and prints `is there; left as it is: cotx hooks`. Such a file gets no list from `init`. `cotx hooks --restore` adds our two hooks and the missing lines of the list behind your own, removes nothing, and keeps the old file as `settings.before-cotx.json`. By hand, add the two entries with the full path of your `cotx.exe`, backslashes doubled:

```json
{
  "hooks": {
    "SessionStart": [
      { "hooks": [ { "type": "command", "command": "C:\\Users\\you\\cortex\\.cotx\\cotx.exe", "args": ["hook", "start"] } ] }
    ],
    "UserPromptSubmit": [
      { "hooks": [ { "type": "command", "command": "C:\\Users\\you\\cortex\\.cotx\\cotx.exe", "args": ["hook", "say"] } ] }
    ]
  }
}
```

If the file already has `SessionStart` or `UserPromptSubmit`, add the inner `{ "hooks": [...] }` entry to that list. What the hooks do: [how-it-works.md](how-it-works.md#the-two-hooks).

## If other plugins are there already

Superpowers, Beads or anything else you installed in Claude Code before:

- `init` and `install.cmd` write only inside the Cortex home you pick, and add its `.cotx` folder to your Path if you leave that box ticked. They do not open or change the `.claude` folder in your user folder, other projects, or a plugin.
- So a plugin installed for your whole account keeps working in the rooms too: its hooks run and its skills are listed in every chat, next to the card. If you do not want it there, turn it off for the Cortex home in Claude Code.
- To have its skills as an index instead, see [Add skills from anywhere](make-it-yours.md#add-skills-from-anywhere).
- Two lists of work confuse a room. If another tool keeps tasks too, let the rooms use only the tickets of Cortex.
- If you pick a folder that already has a `CLAUDE.md`, or room folders with a `settings.json`, those files are left as they are and `init` says so. Add the lines of `.cotx\praxis\departments\CLAUDE.template.md` to that `CLAUDE.md`, and run `cotx hooks`.

## Secret files a room may not read

The same file holds `permissions.deny` rules, taken from `<home>\.cotx\praxis\departments\core\deny.json`. They name `.env` and its usual variants (not `.env.example`), private keys (`*.pem`, `*.key`, `*.ppk`, `*.p12`, `*.pfx`, `id_rsa`, `id_ed25519` and the like), `credentials.json`, `.git-credentials`, and your `.ssh`, `.aws`, `.azure`, `.kube` and `gcloud` folders. How the rules work: [Claude Code permissions](https://code.claude.com/docs/en/permissions).

**What it stops**, going by that documentation (not yet tried with a live chat):

- Claude Code's own file tools reading or searching a named file, and editing or writing it.
- Shell commands that Claude Code recognises as reading a file, such as `cat .env`.

**What it does not stop:**

- A program the room runs, such as a Python or Node script, or a command that reads without naming the file, such as `grep -r`.
- PowerShell commands such as `Get-Content`: the documentation does not say these rules cover them. Do not count on it.
- A file an MCP server opens itself.
- A secret in a file with another name.
- `.env.<another word>` outside the folder of the room that is chatting.
- A chat opened in a folder that is not a room folder.

It also keeps a room from a harmless file of these names, such as a public certificate in a `.pem` file or a folder called `.env`.

**Turn it off.** For a room that exists, delete lines from `permissions.deny` in its `.claude\settings.json`, or the whole list; running `init` again does not put them back. `cotx hooks --restore` does, in a file where it has to put a hook back; make `deny.json` `[]` first if you do not want that. For rooms made later, edit `deny.json`, or make it `[]`. An upgrade replaces `deny.json` with the shipped one.

## Upgrade

Close the chats. Get the new source, build it as above, then:

```powershell
Copy-Item -Force target\release\cotx.exe "$Cortex\.cotx\"
Copy-Item -Recurse -Force praxis\* "$Cortex\.cotx\praxis\"
Copy-Item -Recurse -Force skills\* "$Cortex\.cotx\skills\"
cotx init software-house
```

In the last line name everything you installed.

| What | After these steps |
|---|---|
| The program | replaced |
| The ledger and its history | kept |
| Files in `.cotx\praxis` and `.cotx\skills` that came with Cortex | replaced, your edits to them included |
| Your own departments, praxis files and skills there | kept |
| Rooms, rules and flows that are new in the departments | added |
| Rooms, rules and flows already in the ledger, also if the department text changed | not changed |
| Keys that the new departments no longer have | stay |
| The index line of a skill whose description changed | not changed; the skill file itself is new |
| `CLAUDE.md` and existing `settings.json` files | not changed |

To take a new rule or flow text, copy it from the department's file and use `cotx set --as ORC`: see [make-it-yours.md](make-it-yours.md).

## Back up and restore

The start hook copies the ledger to `.cotx\backup\ledger-<date>.db` once a day and keeps the last 14. These are on the same disk. For your own copy, close the chats and copy `.cotx\ledger.db` elsewhere.

To restore, close the chats. Set the present ledger aside, then copy a backup into its place:

```powershell
Move-Item "$Cortex\.cotx\ledger.db" "$Cortex\.cotx\ledger.db.before-restore"
Get-ChildItem "$Cortex\.cotx\backup"
$Backup = (Get-ChildItem "$Cortex\.cotx\backup\ledger-*.db" | Sort-Object Name | Select-Object -Last 1).FullName
Copy-Item $Backup "$Cortex\.cotx\ledger.db"
```

The third line picks the newest backup; name another file if you want an older one. Everything written after that backup is not in the restored ledger. If a file `ledger.db-journal` is there, move it away together with `ledger.db`.

## Move to another machine or folder

1. Close the chats. Copy the whole home to the new place. A `cotx.exe` built for Windows runs on Windows only.
2. The `settings.json` files hold the old full path of `cotx.exe`. Set `$Cortex` to the new home and list the ones that call `cotx`:

```powershell
$Old = Get-ChildItem "$Cortex\projects" -Recurse -Force -Filter settings.json | Where-Object { $_.Directory.Name -eq ".claude" -and (Select-String -Path $_.FullName -Pattern "cotx" -Quiet) }
$Old.FullName
```

3. If `init` wrote them and you changed nothing, remove them. In a file that holds your own settings or your own list of denied files, correct the path by hand instead.

```powershell
$Old | Remove-Item
```

4. Set the PATH as above, then run `init` with everything you installed. It writes the missing files with the new path.

```powershell
cotx init software-house
```

## Remove

Copy `.cotx\ledger.db` and `.cotx\backup` first if you want the history. List the hook files with the first command of step 2 above. Delete those that `init` wrote; from a file that is yours, take out the two entries. Then, if `.cotx\skills` and `CLAUDE.md` at the top of the home hold nothing of your own:

```powershell
Remove-Item -Recurse -Force "$Cortex\.cotx"
Remove-Item "$Cortex\CLAUDE.md"
```

Your work under `projects` stays. Take the folder off your Path. The `web-hairline` skill can install `playwright-core` outside the home; delete that too if you used it.
