# Install at the client

**Before**

- Whose machine, whose Claude account, who pays. An account is never shared.
- Which data may be read by an AI service: the client says yes in writing.
- Install by hand, as `docs\install.md` of the release says: no team of `install.cmd` is this client's. Mac and Linux: never tried.
- A home for each client. Never one ledger for two clients.

**Bring**

- The release's `cotx.exe`, `praxis` and `skills`; `.cotx/praxis/departments/<client>/`, the client's own skills and the data files the job reads. Not the ledger, not the measuring files, not your own keys or notes.

**On their machine, each line seen, not assumed**

1. Put all of the above in place, then `cotx init <client>`. `cotx me --as MAG` prints a card.
2. The files with passwords are on the list a room may not read (`.claude/settings.json` of each room).
   A person adds the locks again, by [build.md](build.md), and they are tried.
3. The client signs in to each tool; one thing is read with it.
4. The folder is in the client's backup. The ledger's own copies lie on the same disk.
5. The client gives one real job in their own words and opens the result.

**Leave behind**, on one page: which chat to open, what it does and does not do, how to change a rule, who to ask, how to stop it and take it away.
