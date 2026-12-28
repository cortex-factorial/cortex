# Way B: a file the user fills in

**Not yet proven in a real chat: that the filled-in file never comes back into the chat. So the deny rule of section 1 comes first, and there is no file before it is in place. Tell the user this in one line; they can take way A instead.**

You make a file with names and empty values. The user pastes, saves and says *done*. You never see what is in it.

**Never touch the file with Read, Write, Edit, Grep or `@`, and never `cat`, `grep`, `diff`, `git add` or `git diff` it.** Claude Code may show a chat a file it knows again when that file has changed, and the values would stand in the transcript. Do not search the folder it lies in with the shell either.

## 1. Where, and under which name
- Name: `.env.<word>`, for example `.env.deploy`. The deny rule below then covers it.
- Only the deploy needs it: `projects/<project>/work/` in the home. A program on this computer needs it: where that program reads it.
- Never in a folder that is synced (OneDrive, Dropbox, iCloud, Google Drive).
- One file for one destination: `gh` sends **every** name in the file.

**The deny rule first.** Ask the user to confirm that this chat has it. It does not: propose this rule, wait until the user says it is in, and only then make the file. The user puts it into `.claude/settings.json` of the folder the chats start in; you do not write it.

```json
{ "permissions": { "deny": ["Read(.env)", "Read(.env.*)", "Read(!.env.example)"] } }
```

It keeps Claude Code's own tools and commands such as `cat` away, and the notice about a changed file. It does not stop a script or `grep -r`.

## 2. The script
Save this once as `projects/<project>/work/key-file.js`. It holds no value.

```js
// make  <file> NAME "where to get it" [NAME "where"]...   a new file, names only, after git was seen to ignore it
// check <file> NAME [NAME]...                             filled or empty for each name. No value, no length, no line is ever printed
const fs = require('fs'), path = require('path'), { spawnSync } = require('child_process');
const [cmd, file0, ...rest] = process.argv.slice(2), NAME = /^(?!GITHUB_)[A-Z_][A-Z0-9_]*$/;
const end = (t, code = 1) => { console.log(t); process.exit(code); };
if (!['make', 'check'].includes(cmd) || !file0 || !rest.length) end('usage: make <file> NAME "where" ... | check <file> NAME ...');
const file = path.resolve(file0), dir = path.dirname(file), base = path.basename(file);
if (!/^\.env(\.[\w-]+)?$/.test(base) || base === '.env.example') end('the file is called .env or .env.<word>');
const names = cmd === 'make' ? rest.filter((x, i) => i % 2 === 0) : rest;
names.forEach((n, i) => { if (!NAME.test(n)) end(`name ${i + 1} is not in capitals, digits and _`); });   // what was typed is not repeated: it may be a value
if (cmd === 'make' && (rest.length % 2 || rest.some((x) => /[\r\n]/.test(x)))) end('each name needs one line that says where to get it');
const git = (...a) => spawnSync('git', ['-C', dir, ...a], { encoding: 'utf8', env: { ...process.env, LC_ALL: 'C' } }), top = git('rev-parse', '--show-toplevel');
if (top.error || (top.status && !/not a git repository/i.test(top.stderr))) end('git gives no answer for this folder: nothing done');
const inGit = top.status === 0, ignored = () => git('check-ignore', '-q', '--', base).status === 0;
if (inGit && git('ls-files', '--error-unmatch', '--', base).status === 0) end('git tracks this file: nothing done. Take it out of git first (git rm --cached), and count every value that was ever in it as leaked');
if (cmd === 'make') {
  if (/[\\/](OneDrive|Dropbox|Google ?Drive|My Drive|iCloud ?Drive|Mobile Documents)[^\\/]*[\\/]/i.test(file)) end('this folder is synced: choose another one');
  if (fs.existsSync(file)) end('the file is there already: nothing done, not opened');
  if (inGit && !ignored()) {
    const list = path.join(dir, '.gitignore'), old = fs.existsSync(list) ? fs.readFileSync(list, 'utf8') : '';
    fs.writeFileSync(list, old + (old && !old.endsWith('\n') ? '\n' : '') + '/' + base + '\n');
    if (!ignored()) end('git still does not ignore it: nothing made. Look at the .gitignore files');
    console.log('added to .gitignore: /' + base);
  }
  const text = ['# Paste each value between the two quotes, save, close, and say done in the chat.', '# A value that has a \' in it or more than one line does not go here.', ''];
  names.forEach((n, i) => text.push('# ' + rest[2 * i + 1], n + "=''", ''));
  try { fs.writeFileSync(file, text.join('\n'), { flag: 'wx', mode: 0o600 }); } catch (e) { end('not made: ' + e.code); }
  end(`made: ${file}\n${inGit ? 'git ignores it' : 'it lies in no git repository'} · names: ${names.join(', ')}`, 0);
}
let lines; try { lines = fs.readFileSync(file, 'utf8').replace(/^\uFEFF/, '').split(/\r?\n/); } catch (e) { end('not read: ' + e.code); }
const seen = {}, out = [];
lines.forEach((l, i) => {
  if (!l.trim() || /^\s*#/.test(l)) return;
  const m = /^([A-Z_][A-Z0-9_]*)=(.*)$/.exec(l), n = m && names.includes(m[1]) ? m[1] : null;
  if (!n) return out.push(`line ${i + 1}: not one of the names asked for`);
  if (seen[n]) return out.push(`line ${i + 1}: ${n} is there twice`);
  const v = m[2].trimEnd();   // the form is NAME='value': no ' inside, and no \ right before the last one
  seen[n] = !v || /^'\s*'$/.test(v) ? 'empty' : /^'[^']*[^'\\]'$/.test(v) ? 'filled' : 'not in the form NAME=\'value\'';
});
for (const n of names) out.push(`${n}: ${seen[n] || 'missing'}`);
if (inGit && !ignored()) out.push('git does not ignore this file');
end(out.join('\n'), names.every((n) => seen[n] === 'filled') && out.length === names.length ? 0 : 1);
```

## 3. Make it, and send the user this
`node projects/<project>/work/key-file.js make <file> <NAME> "<page, and which right>" …`

> The file is ready: `<full path>`. Open it in a plain editor, not in one that Claude Code is connected to. The line above each name says where to get the value. Paste it between the two quotes, save, **close the file**, and write **done**. Save each value in your password manager too. Paste nothing here.

## 4. Check
`node projects/<project>/work/key-file.js check <file> <NAME> …`: one line for each name, exit 0 when all are filled. `empty`, `missing` or `not in the form`: say the name or the number of the line, the user puts it right. A value with a `'` in it or of several lines goes way A.

Do not go on before the exit is 0: `gh` prints the line itself when it cannot read one.

## 5. To GitHub, by the user
In a terminal of their own, outside the editor and not with `!` in this chat:

> `gh secret set -f "<full path>" --repo <owner>/<repository>` (with an environment: `--env production`)
> `gh` has to be signed in (`gh auth login`). Tell me only **done** or **error**, do not paste what it printed.

That sign-in stays on the computer and every program can use it. The user does not want that: `gh auth logout` afterwards. Then confirm by name (step 3 of the skill).

## 6. The file afterwards
- **Only the deploy needed it**: the user says that the originals are saved; then delete it (`rm <file>`) and see that it is gone (`ls -a <folder>`). An editor may have kept a copy of its own.
- **A program on this computer needs it**: it stays where it is, ignored by git, in no synced folder. A `.env.example` with the names and no values goes into git; write it from the names, never from the file.

Then the entry (step 4 of the skill) with every place: the repository or environment, the host, and `this computer: <full path>`, or `this computer: none, file deleted on <date>`.

## What stays open
A program you run can read the file, and so can a chat that means to. The rule and the ignore line catch accidents, no more.

The documentation of Claude Code does not say whether a file that only the shell made can come back into a chat when it changes. So no way B without the rule in place, and a chat that does show a line of the file after *done* counts as a leak: `leaked.md`.
