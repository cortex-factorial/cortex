<p align="center"><img src="art/hero.jpg" width="100%" alt="Cortex Harness: a pixel-art cavern with a glowing blue core in the middle, lamp-lit department chambers around it, and small workers carrying tickets along glowing paths. On a ledge above them stands a girl in a white coat and glasses, holding a glowing tablet. A shared memory and ticket ledger for your Claude Code chats."></p>

I had about twenty AI rooms working for me, and I was the only one who remembered anything. So I built them a memory I could check. Twelve weeks later, sixty-two rooms had worked in it.

**Cortex Harness is one Rust program, `cotx`, that gives your Claude Code chats ("rooms") a shared record of what was ordered, who did it, who checked it and why.**

It is a work tool, not a game. The cave is just how we picture it.

[How it works](docs/how-it-works.md) · [Install](docs/install.md) · [First day](docs/first-day.md) · [Departments](docs/departments.md) · [Make it yours](docs/make-it-yours.md) · [Commands](docs/commands.md) · [FAQ](docs/faq.md)

<img src="art/banner-used.png" width="100%" alt="We dug here first">
<img src="art/skyline.svg" width="100%" alt="Bar chart of tickets ordered per day from 3 October to 28 December 2026, 633 on the busiest day. 7,234 tickets ordered, 6,328 checked and closed, 669 times sent back, 2,924 decisions kept.">

We ran our own work on this before we packed it for you: software, accounting, websites and marketing. In twelve weeks, 2,446 orders from me became 7,234 tickets. 6,328 were checked and closed. Work was sent back 669 times.

<sub>Counted from our own ledger, 3 October to 28 December 2026. That ledger is the older in-house system Cortex Harness 1.00 was rebuilt from. The numbers show how much we used it, not that it beats another tool.</sub>

<img src="art/banner-dig.png" width="100%" alt="Dig your first chamber">
<img src="art/scene-dig.svg" width="100%" alt="A worker breaks through the rock with a pickaxe while another hangs the first lamp in a new chamber.">

On Windows, with Claude Code installed:

1. Get the zip from the [Releases page](https://github.com/cortex-factorial/cortex/releases) and unzip it.
2. Double-click `install.cmd` and pick your team: software house, accounting office, web studio, or "Pick your own" (FDE mode): tick what a client needs, and your assistant recommends the setup.
3. Open the folder it names as a chat in Claude Code.

The program is not signed, so Windows may ask before it runs. From a clone, `install.cmd` builds the program first; for that you need Rust and a C compiler.

<details>
<summary>By hand, in PowerShell</summary>

```powershell
cargo build --release --target-dir target
$Cortex = "$env:USERPROFILE\cortex"; New-Item -ItemType Directory -Force "$Cortex\.cotx" | Out-Null
Copy-Item target\release\cotx.exe "$Cortex\.cotx\"; Copy-Item -Recurse praxis, skills "$Cortex\.cotx\"
$env:Path = "$Cortex\.cotx;$env:Path"
cotx init accounting-office
```

</details>

More on PATH, hooks and upgrades: [install guide](docs/install.md). What to say first: [your first day](docs/first-day.md).

<img src="art/banner-send.png" width="100%" alt="Send a ticket into the dark">
<img src="art/ticket-road.svg" width="100%" alt="Animation: a ticket travels from you to a room, through the check gate, into the core. Every step is kept with who and when.">

Open the chat of your assistant room and say it in your own words:

> Add our opening hours to the home page. I want to see them when I open it on my phone.

You type no commands. The room turns your words into a ticket, with what you expect to see, and hands it to the orchestrator, who does it or passes it on. You open each room's chat once; after that the rooms can wake each other with the ticket number. [How it works](docs/how-it-works.md)

<details>
<summary>What the rooms run</summary>

```powershell
cotx issue --as MAG --to ORC --in shop/site `
  --title "Add opening hours to the home page" `
  --uat "The home page shows the opening hours"
```

</details>

<img src="art/banner-gate.png" width="100%" alt="Nobody closes their own work">
<img src="art/scene-gate.svg" width="100%" alt="A worker waits at an amber gate with a ticket while an inspector studies the finished model through a magnifying glass.">

The room that does the work cannot pass it. Only the room that asked can check or reject, and it has to write down what it saw.

<img src="art/terminal-gate.svg" width="100%" alt="Terminal: ticket 110 is issued, accepted and delivered. ORC tries to check its own delivery and is refused: only MAG may check ticket 110. MAG then checks it.">

<sub>Real `cotx` output from a throwaway home, long lines wrapped. A room is a name given to the program, not a verified identity.</sub>

<img src="art/banner-pick.png" width="100%" alt="Pick your praxis">
<img src="art/scene-wing.svg" width="100%" alt="A whole wing of the cave behind one archway: several connected lamp-lit chambers with workers in each, and a glowing path leading back to the core.">

A **praxis** (*prâxis*) is a mini harness for one kind of workplace: the roles, flows, rules and skills that turn a few chats into a working team. Cortex is the harness; the praxis is the part you swap. It is named after the Greek word for doing, which neurology also uses for the brain's skill of carrying out a learned action.

Every praxis is made of four parts. This is what they look like in the accounting department:

| Part | What it settles | For example |
|---|---|---|
| **Role** | who does what, and what they may not do | The books checker (`ACK`) opens the document and compares every number; it never enters one. The bookkeeper (`ACL`) enters them; it never says its own entry is right. |
| **Flow** | in which case who hands work to whom, and who gets it back | a receipt comes in: the books checker orders → the bookkeeper drafts → the books checker compares it with the paper → wrong: back to the bookkeeper; right: the bookkeeper enters it |
| **Rule** | what holds in every step, and why | every sum is worked out twice, in two ways; no room pays or transfers anything |
| **Skill** | how one room does its own part well | `read-document`: how the bookkeeper reads a long document |

A flow is a relay between rooms. Here is one from `software-house`:

<img src="art/relay.svg" width="100%" alt="A customer reports an issue: the Bridge (BRG) takes the card, Customer service (SVC) reproduces the issue first, the Software lead (SWL) splits and checks the work, the Developer (SWD) mends and tests it, and DevOps (DVO) puts it on staging by itself, asks you in its own chat before production, and goes live only after your yes. Each ticket goes out to the next room, and each result comes back to the room that asked, which checks or rejects it. Skills: bridge-card for the Bridge, service-handoff and service-reply for Customer service, software-ticket and software-review for the lead, software-build and eng-verify for the developer, devops-place-key for DevOps.">

Each room brings skills for its own part. `bridge-card` is how a card is read and answered, `service-handoff` how a report is tried and passed on, `service-reply` how the customer is answered. With `eng-verify` the developer compiles, lints and runs every test before handing the work back.

Staging runs without you. Production waits: DevOps asks in its own chat, your assistant tells you that a question is open and where, and only what you type in the DevOps chat counts. That is a rule the rooms follow, not a lock, so protect your production branch on the Git host as well.

Pick the one that is closest to your work:

| Praxis | Its own department | Roles | Flows | Rules | Skills |
|---|---|---|---|---|---|
| `accounting-office` | accounting: documents, invoices, month-end | 7 | 15 | 48 | 6 |
| `software-house` | software and DevOps: build, fix, test, release | 9 | 18 | 60 | 11 |
| `web-studio` | web: pages, posts, sales material | 7 | 14 | 51 | 16 |

All three also bring your assistant, the orchestrator, a project room that keeps a client's work together over weeks, customer support, and a bridge to an outside board. It is all plain JSON and Markdown: read it, change it, add your own.

```text
praxis/
  accounting-office.json     which departments belong together
  departments/accounting/
    agent.json     roles
    flow/          document.json  invoice.json  month-end.json
    rule.json      rules, each with its reason
    skill.json     the skills it uses
```

Only want one department? That works too: `cotx init web`. [Meet the departments](docs/departments.md)

<img src="art/banner-memory.png" width="100%" alt="The core remembers">
<img src="art/scene-memory.svg" width="100%" alt="In a library around the glowing core, one worker reads an old stone tablet and another adds a new one to the stack.">

Months later, ask any room:

> Why are the opening hours under the header?

The room looks it up by keyword and answers from the row: what was decided, by whom, when and why. Rooms write these rows as they work; you do not.

<details>
<summary>What the rooms run</summary>

```powershell
cotx log --as ORC --in shop/site --kind decision `
  --title "Opening hours live under the header" `
  --body "Why: visitors look there first. By: the owner."
cotx find "opening hours"
```

</details>

Changing a rule adds a new row and keeps the old one. In normal use `cotx` neither edits nor deletes history; whoever owns the machine can.

<img src="art/banner-build.png" width="100%" alt="Build your own chamber">
<img src="art/scene-build.svg" width="100%" alt="Workers unroll a blueprint and carry beams and a stove into a freshly dug kitchen chamber as a new glowing path is connected.">

Need a kitchen? Make `.cotx\praxis\departments\kitchen\agent.json` in your Cortex home, say who lives there, then:

<details>
<summary>What you run</summary>

```powershell
cotx init kitchen
```

</details>

You can add a whole praxis of your own with one small file.

Found a set of skills somewhere? `cotx skills <folder>` puts their names and descriptions into the ledger. The set is one line on each room's card, however many skills it holds, and a room opens only the one it needs. Its hooks are not taken over. [Add skills from anywhere](docs/make-it-yours.md#add-skills-from-anywhere)

The full recipe: [make it yours](docs/make-it-yours.md). Every command: [commands](docs/commands.md).

<img src="art/banner-before.png" width="100%" alt="Before you dig">

- **It costs more.** More chats, more time and more tokens than asking one chat.
- **You open the first chat of each room.** After that rooms can wake each other, where your app lets chats message each other and they run in the same permission mode.
- **It is built for Claude Code.** The `cotx` commands run in any terminal; the room cards, settings and skills are made for Claude Code.
- **With Claude Code it has been used on Windows only.** The tests also pass on GitHub's macOS and Linux machines, and an earlier build was used on a Mac with another chat tool. The installer window is for Windows.
- **Secret masking catches some shapes, not all.** Keep secrets out of the folders rooms work in.

Read [KNOWN-ISSUES.md](KNOWN-ISSUES.md) before you start. Questions: [FAQ](docs/faq.md).

---

<p align="center"><img src="art/icon.png" width="72" alt="Cortex Factorial"><br><b>MIT License</b><br>First opened to everyone at the New Year countdown, 1 January 2027, 00:00 in Bangkok.</p>

Cortex Harness is MIT licensed ([LICENSE](LICENSE)); skills made by others keep their own terms ([THIRD_PARTY.md](THIRD_PARTY.md)).

Designed and directed by me. Code written with Claude, under the same ledger it was building.

Contributor: Prajuk Kongrugpawndamrong ([@gcoderbh](https://github.com/gcoderbh)), whose work is behind `cotx help <command>`, the `--kind` and `--room` filters, `cotx retire`, `--body-file`, the settings merge and the checks on three systems.
