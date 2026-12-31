# Questions

## Is my data sent anywhere?

`cotx` has no network code: the ledger is a file on your machine. What you type in a chat goes to the model provider, as in any Claude Code chat, and so does what a room reads, including the room card and ledger rows. Some skills use outside tools that reach the network, such as `npx` or `gh`.

## Can history be changed?

In normal use `cotx` neither edits nor deletes history. Whoever owns the machine can remove the triggers and edit the file.

## What does it cost?

It costs more. An order goes through several rooms, so it takes more chats, more time and more tokens than asking one chat. `cotx` itself calls no paid service; what you pay for is your use of Claude Code.

## Why does it not wake chats?

`cotx` is a command line program. It runs when somebody calls it and has no way to open or message a chat. The rooms wake each other through your app, where it has a tool to message a chat and the chats run in the same permission mode; in another mode the message waits for your yes in the receiving chat. You open the first chat of each room.

## Does it work without Claude Code?

The commands work in any terminal: orders, checks, log and search. The hooks, `settings.json` and the skills are made for Claude Code.

## Can two people use it?

It is made for one owner. The ledger is one local file, there are no accounts, and a room is whatever `--as` says. Sharing a home between people or machines has not been tried.

## Mac or Linux?

The tests and a release build pass on GitHub's macOS and Linux machines. The installer window is for Windows; elsewhere build it with Rust and follow [Install by hand](install.md#install-by-hand). An earlier build was used on a Mac with another chat tool. Nobody has tried those steps, or a Claude Code chat, there yet.

## Is the search smart?

It is keyword search: a row must hold all the words you give. When none does, rows that hold some of them are listed as near matches.

## What about passwords and keys?

Some shapes are masked before writing, and others get through. Read [KNOWN-ISSUES.md](../KNOWN-ISSUES.md) and keep secrets out of the repositories rooms work in.

## Where do I report what is wrong?

See [CONTRIBUTING.md](../CONTRIBUTING.md).
