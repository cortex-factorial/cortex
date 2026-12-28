# A value is where it does not belong

In the chat, a file, a commit, a log, a picture or a command.

1. **Stop.** Do not repeat it, not even a part of it. Do not try whether it works, do not place it, do not write it into a file. Do not search for it: the search would hold it too.
2. Say this, and wait:

   > A key was just written where it does not belong. I have not used it. Please open the page where you made it and **revoke it now**. It does not help to delete the message: it was sent, and the chat is a text file on this computer. Then make a new one and put it only on the page I named. Tell me: revoked.

3. The key is needed by something live: say what stops working until the new one is placed. The user decides; revoking first is the rule.
4. Look at the entry for all places (`cotx find "Key <NAME>" --in <project>`) and go through "Replace or withdraw" of the skill with every one of them.
5. In a **commit**: revoking is what helps. Taking the line out again does not, others may have the old commit.
   In a **log**: the user revokes the key, then deletes the logs of that run (the run, the three dots, *Delete all logs*).
   In a **file** of this home: say which file, by its name. The user deletes it.
6. Write it down, by name only:

```
cotx log --as <your room> --in <project> --kind incident --title "Key <NAME> was seen in <the chat | a log | a commit>; revoked: <yes, date | not yet>" --body "ticket <ticket>"
```

Until the user has said *revoked*, the ticket stays open and the entry says `leaked, not revoked yet`.

The user says "it is only a test key" or "use it anyway": the same steps. You cannot see what it opens.
