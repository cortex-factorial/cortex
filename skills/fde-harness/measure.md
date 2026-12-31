# Measure

Agree on this before anything is built. Otherwise the result decides what counts.

1. **Jobs.** 5 to 10 finished ones with a known right answer: ordinary ones, one hard one, one that must be refused or asked about. Copies only, in a home of its own (below), never the client's live files.
2. **Right means.** For each job 3 to 7 lines that anybody can check by opening the result: a number, a name, a file, a question that was asked.
3. **Today.** How long the job takes now and how often it goes wrong. Not known: write "not known", do not guess.
4. **The line.** Which jobs must pass, and what may never happen even once.
5. **Run.** A new chat for each job, the client's own words, no hints. A room opens no chat: the owner opens each and pastes the job. The room that made a result does not judge it.
6. **Write down.** One line a job: pass or fail, what was opened, time from start to end, how often it was sent back, tokens if the app shows them.

| What failed | Change |
|---|---|
| it did not know something | a fact or a file, not a rule |
| it knew and did it anyway | the check of that flow step |
| handed to the wrong room | the `when` of the flow |
| right, but too slow or too costly | fewer roles |

One change at a time, then the same jobs again, all of them. A job is never made easier to pass it.

Running this uses tokens: say first how many chats one round takes, and that a round after a change runs them all again, then ask. A few passes show that it can work, not that it always will.

## A home of its own

In PowerShell. `$From` is the home, `$To` a new empty folder outside it.

```powershell
New-Item -ItemType Directory -Force "$To\.cotx" | Out-Null
Copy-Item "$From\.cotx\cotx.exe" "$To\.cotx\"
Copy-Item -Recurse "$From\.cotx\praxis", "$From\.cotx\skills" "$To\.cotx\"
& "$To\.cotx\cotx.exe" init <client>
$env:Path = "$To\.cotx;$env:Path"
```

Put in the files a job reads, not the right answers, and the same locks ([build.md](build.md)). The owner starts `claude` from this window, in the room folder under `$To`: elsewhere `cotx` by name reaches the first ledger.

After the start: the same numbers after two weeks, from the tickets in the ledger.
