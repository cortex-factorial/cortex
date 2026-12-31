# Contributing

## Build and test

```powershell
cargo build --release
cargo test
```

The upgrade tests are left out of a plain run. They make a home with an earlier `cotx.exe`, named in `COTX_OLD`, and put the new one on top:

```powershell
$env:COTX_OLD = "C:\path\to\earlier\cotx.exe"
cargo test --test upgrade -- --ignored
```

The tests have only been run on Windows. `.github/workflows/ci.yml` runs the format check, clippy, the tests one at a time and a release build on Windows, macOS and Linux; it has not run yet. The tests copy `praxis\` and `skills\` into throwaway homes, so a change there can make a test fail.

## One matter per commit

A commit holds one change and its test. The message says what changed and why, in plain words.

## No comments in code

Code holds no comments. Names and tests say what it does.

## Text or code

| What | Where |
|---|---|
| rooms, rules, flows, permissions, tool names | `praxis\departments\<department>\` |
| which departments come together as a praxis | `praxis\<name>.json` |
| instructions for doing a kind of work | `skills\<name>\` |
| what the program must enforce: states, who may do a step, masking, storage, commands, hooks | `src\` |

A sentence a room should follow is a rule or a flow step, not code. Something that must hold even when a room does not follow its text belongs in `src\`, with a test in `tests\`.

A skill from elsewhere brings its `LICENSE`, its source and commit, and a line in [THIRD_PARTY.md](THIRD_PARTY.md).

## Problems

Open an issue with the command you ran, what it printed, what you expected, and your system. Leave out keys, passwords and the contents of your ledger.
