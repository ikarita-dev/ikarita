---
type: Spec
title: "ikarita v0 spec — the commands: open, skill, share and hook"
description: "Specifies the steps, the options, the text output and the help text of ikarita open and ikarita skill, and gives the reference of share, unshare and hook."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-20T09:47:39+09:00" }
---

This file is the third of five files on the commands. It gives the steps,
the options, the text output and the exact help text of `ikarita open`
and `ikarita skill`, and the reference of `share`, `unshare` and `hook`.
The common rules are in
[The commands: the common rules](/spec/10a-commands.md); `map` and
`check` are in [The commands: map and check](/spec/10b-commands-map-check.md).
The JSON result of each command and the text of each message are in
[The commands: JSON and messages](/spec/10d-commands-output.md).

# ikarita open

Writes the interactive page of the working folder, with the changes that
are not committed, as one file, and opens it in the browser (D61, D89).

1. Check the arguments. Without `--out`, check the address of the share
   service: `--service`, else the variable `IKARITA_SHARE_SERVICE`, else
   the default, with the checks of
   [Sharing: the snapshot and the link](/spec/14a-sharing.md) ("The
   address of the service"); a bad address stops with `bad-service`,
   before the repository (D192). Then the position text with the steps 1
   to 3 of "The position text" ([the common rules](/spec/10a-commands.md)).
2. Check the repository and git. Do the repair of the setup and the
   check of the hooks (D70, D121;
   [Freshness: the setup](/spec/11b-freshness-setup.md)).
3. Delete the old temporary folders
   ([The compared point](/spec/13a-compared-point.md), "The cleanup").
4. Make the map of now. A reader error stops the command with exit 2,
   with no page and no look.
5. Choose the compared point: `--since <revision>`, else the default rule
   of `13a`. A `--since` that is not a commit stops the command with
   `since-not-commit`, exit 2. Make the map of the compared point, the
   change ([The core: the change](/spec/07c-core-change.md)) and the ages
   ([The age of a description](/spec/13b-description-age.md)). A failure
   of the map of the compared point is a warning (`13a`); the page has an
   empty change view.
6. Check the position with step 4 of "The position text".
7. Make the snapshot ([Sharing](/spec/14a-sharing.md)), with `start` = the
   canonical text of the position.
8. Write the page ([The interactive page](/spec/12a-interactive-page.md)):
   in the mode `local` to the page file below, with the share service in
   its content policy and its `<meta>` (12g, D192), or in the mode `file`
   to the file of `--out`, with no share service.
9. Without `--out`: record the look (`13a`), then open the browser.
10. Print the result, and the note of `15` when the installed skill is for
    a different version of the tool.

After step 4, when the committed map is older than the tool (the rule of
`check`: only a release build, [Freshness: the CI job](/spec/11c-freshness-ci.md),
"The builds"), `open` prints the note `map-older` of `10d`, also with
`--json` (in `warnings`) and before it serves the page. The page of step 8
and the served page name the version of that map in a
`<meta name="ikarita-map-older">`, for a line of the legend
([The views](/spec/12c-page-views.md), "The legend panel"; D497). The
page is the map of now; the old map is the committed map that agents and
CI read. `open` never writes the map: the hook of the next commit or
`ikarita map` updates it, so the owner chooses when the version of the map
goes up (a raise stops an older tool of a teammate with `tool-older`).

`open` uses no network. It never writes in the repository. Its page in
the mode `local` uses the network only after a click on `Share`, and only
to send the locked map to the share service of step 1 (D192;
[Sharing: the commands](/spec/14c-share-commands.md), "Share from the
page").

## The page file

Without `--out`, the page is in the cache folder of the user, never in the
repository:

| System | Folder |
| --- | --- |
| macOS | `~/Library/Caches/ikarita/pages/` |
| Linux | `$XDG_CACHE_HOME/ikarita/pages/` when `XDG_CACHE_HOME` is an absolute path, else `~/.cache/ikarita/pages/` |

- `~` is `HOME`. When `HOME` is not set or is empty: the error
  `no-cache-folder`, exit 2.
- The file name is `<name>-<hash>.html`. `<name>` is the last folder name
  of the root, with each byte that is not `A`–`Z`, `a`–`z`, `0`–`9`, `.`,
  `_` or `-` written as `_`, cut to 60 bytes. `<hash>` is the first 12
  lowercase hexadecimal digits of the SHA-256 of the bytes of the absolute
  root, after its symbolic links are resolved. Example:
  `example-shop-3b1f0c9a42de.html`. So two repositories with the same
  folder name get two files, and each worktree gets its own file, because
  each page shows the working folder of one worktree.
- The tool makes the folders with the mode 700, and writes the page with
  the mode 600 to `.<file name>.tmp-<process id>` in the same folder,
  then renames it. The page of a run replaces the page of the run before.
- After the write, the tool deletes each file `*.html` in that folder
  whose modification time is older than 30 days.

## The browser

- macOS: `open <absolute path of the page>`. Linux:
  `xdg-open <absolute path of the page>`. The address has no `#`: the
  start position is inside the page, because `open` of macOS drops the
  part after `#` of a file address
  ([The position](/spec/12f-page-position-keys.md)).
- The program gets an empty standard input, and its standard output and
  standard error go nowhere, so that its messages never mix with the
  output of ikarita.
- The tool waits at most 5 seconds for the program. Exit 0, or still
  running after 5 seconds: the browser is open. The tool never stops the
  program.
- The program is not found, or exits with a code that is not 0: the
  browser is not open. The command prints the path of the page and still
  exits 0. The look is still recorded (`13a`).
- With `CI` or `GITHUB_ACTIONS` set to `true` (the rule of
  [Freshness: the setup](/spec/11b-freshness-setup.md) for the hooks),
  the tool starts no program: a CI machine has no person at a browser.
  The browser is not open, as above: line 1 is
  `The browser could not be opened. Open this file in a browser:`,
  `browser` is false, the command exits 0, and the look is still
  recorded.

## --out

`--out <file>` is the file way of sharing (D82). The path is relative to
the current folder. The command writes the page in the mode `file`, opens
no browser and records no look (`13a`).

- The folder of the file must exist. A file at that path is replaced
  (written to a temporary file in the same folder, then renamed). The
  file gets the normal mode of a new file (0666 with the umask).
- A path that is a folder: the error `out-is-folder`. A path inside
  `docs/ikarita/` of this repository: the error `out-in-map-folder`. A
  write that fails: `write-failed`. Each exits 2.
- The page of `--out` has no share service and no button `Share`: the
  variable `IKARITA_SHARE_SERVICE` does not apply, and `--service` cannot
  go with `--out` (the usage error `--service cannot go with --out`,
  exit 2; D192).

## --service

`--service <address>` names the share service of the button `Share` of
the page; without it, the variable `IKARITA_SHARE_SERVICE` (when it is
not empty), else `https://ikarita.dev`. The checks and the normal form
are those of `share`. The address goes into the content policy and the
`<meta>` of the page, never into the snapshot, and not into the text or
the JSON output. `open` sends no request to it.

## The text output

```text
Opened the map of example-shop in the browser.
/Users/dev/Library/Caches/ikarita/pages/example-shop-3b1f0c9a42de.html
Compared with 3f2a9c1, your last look on 2026-12-10. The map of now includes changes that are not committed.
```

1. `Opened the map of <repository> in the browser.`, or, when the browser
   is not open, `The browser could not be opened. Open this file in a browser:`
   `<repository>` is the name of the repository of
   [The core: the map data](/spec/07a-core-map.md): the name of the folder
   of the main worktree.
2. The absolute path of the page, alone on its line.
3. The words of the compared point of `13a` ("The words"), with the end
   about the changes that are not committed (the `git status` call of
   `13a`, "Now") when it applies. In the case
   "the map of the compared point failed", only its first sentence.

With `--out map.html`:

```text
Wrote the map of example-shop to map.html (812345 bytes).
Compared with 3f2a9c1, your last look on 2026-12-10.
The page is not locked: each person who has this file can read the map.
```

The path of line 1 is the path as the person gave it. The last line is
the line of [Sharing](/spec/14a-sharing.md).

## The help

```text
Open the interactive map of the working folder in the browser.

Usage: ikarita open [position] [--since <revision>] [--out <file>]
                    [--service <address>] [--json]

Makes one page that holds everything, also the changes that are not
committed, and opens it. In a terminal, a server on 127.0.0.1 sends the
page and waits, so the page can save your description template and the
descriptions that you edit; stop it with Ctrl+C. With --json, or with no
terminal, the page is a file in the cache folder of the user. The change
view compares with your last look, or with --since. The page uses the
network only after a click on Share: then it locks the map and sends only
the locked map to the share service.

Arguments:
  position             Where the page starts: the text after # in the
                       address of the map, for example
                       'view=impact&open=crate:shop-api'

Options:
  --since <revision>   Compare with this commit (a branch, a tag, HEAD~3)
  --out <file>         Write the page to this file to share it; no browser.
                       The page in the file is not locked and has no Share.
  --service <address>  The share service of Share (default:
                       https://ikarita.dev, or the variable
                       IKARITA_SHARE_SERVICE)
  --json               Print the result as one JSON document
  -h, --help           Show this help

Exit codes: 0 the page is written (also when no browser opens) or the
server stopped, 2 an error.

Examples:
  ikarita open
  ikarita open 'view=change' --since main
  ikarita open --since HEAD        only the changes that are not committed
  ikarita open --out map.html      a file to put on a host or to send
```

# ikarita skill

Installs the skill text that is inside the binary, one time for the
developer, not for each repository (D58, D60).
[The skill](/spec/15-skill.md) owns the text, its mark, the targets, the
steps for each target, the lines that the command prints and its JSON
result. This is the reference.

| Option | Rule |
| --- | --- |
| (none) | Install in each default target of `15`: `~/.claude/skills/ikarita/SKILL.md` when `~/.claude` is a folder, and `~/.agents/skills/ikarita/SKILL.md`. |
| `--dir <folder>` | Install only in `<folder>/ikarita/SKILL.md`; `<folder>` is the folder of skills of an agent tool, relative to the current folder. |
| `--print` | Print the skill text, byte for byte, and install nothing. It cannot go with `--dir`: a usage error, exit 2. |
| `--json` | The result `skill` of `15`. |

- `skill` needs no repository, runs no git, uses no network and asks no
  question. It replaces only a `SKILL.md` with the mark of ikarita (`15`);
  a second run with no new version writes nothing (`unchanged`).
- Exit 0 when each target is `installed`, `updated` or `unchanged`. Exit 2
  when a target is `refused` or `failed`, or `HOME` is not set and no
  `--dir` is given. Each target is independent, so the result `skill`
  (not `error`) is printed also when one target failed, and the exit code
  says it. A `refused` or `failed` line is an error, not an item of
  `warnings`.
- The value of `--dir` is the next word, or the text after `--dir=`. A
  next word that starts with `-`, or an empty value, is "needs a value".
  `--print` with `--dir` gives `--print cannot go with --dir`. `--print`
  needs no `HOME`. A relative `HOME` or `--dir` is from the current
  folder; the path drops each `.` and resolves no link. The value is
  taken from the raw arguments, so a name that is not UTF-8 stays exact.
- A `SKILL.md` that cannot be read is `failed`, with `skill-write-failed`,
  whose system message has no `(os error <n>)`, as in `write-failed`.
- `map` (and `open`) print the note of `15` only when they do their work,
  before the result, so it is in `warnings`; a link is not a skill there.

```text
Install the skill that tells an agent how to use ikarita.

Usage: ikarita skill [--dir <folder>] [--print] [--json]

Writes the skill text inside this binary, one time for you, not for each
repository: to ~/.claude/skills/ikarita/SKILL.md when ~/.claude exists,
and to ~/.agents/skills/ikarita/SKILL.md. It replaces only a skill that
ikarita installed. It needs no git repository.

Options:
  --dir <folder>   Write only <folder>/ikarita/SKILL.md
  --print          Print the skill text; install nothing
  --json           Print the result as one JSON document
  -h, --help       Show this help

Exit codes: 0 the skill is installed or already current, 2 an error.

Examples:
  ikarita skill
  ikarita skill --dir ~/.config/example-tool/skills
  ikarita skill --print
```

# ikarita template

Chooses the description template of the repository and saves it in
`ikarita.toml` ([Description templates](/spec/23a-description-templates.md),
D346, D358). In a terminal (standard input and standard output are
terminals, no `--json`) with no name, it serves the template view of the
page from the local server ([The local server](/spec/23b-local-server.md))
and waits. With a name, it writes `ikarita.toml` at once. With no name and
no terminal, it prints the state and exits 0.

Its help:

```text
Choose where descriptions go: a description file in docs/ikarita/, or a
comment at the top of each code file. ikarita saves it in ikarita.toml.

Usage: ikarita template [file | doc | plain | custom --text <text>] [--json]

In a terminal, with no name: opens the template view of the map in the
browser, from a server on 127.0.0.1, and waits. Choose a template, click
Save, then stop the server with Ctrl+C. Commit ikarita.toml.

With a name, for agents and scripts: writes ikarita.toml at once. With no
name and no terminal: prints the template of ikarita.toml.

The description file, for each language:
  file    docs/ikarita/descriptions/; no code file changes. Agents write
          it with "ikarita describe"

The comments of TypeScript and JavaScript files (Rust keeps //! and Go
keeps // Package <name>):
  doc     /** @file <description> */, in three lines
  plain   // <description>
  custom  your comment, with {description} exactly one time

Before a template, a changed part with no description is only counted.
After it, each commit names the part, and "ikarita check" in CI fails.

Options:
  --text <text>  The text of the template custom
  --json         Print the result as one JSON document
  -h, --help     Show this help

Exit codes: 0 success, 2 an error.

Examples:
  ikarita template
  ikarita template file
  ikarita template doc
  ikarita template custom --text '// Team: web. {description}'
```

# ikarita describe

`describe` writes, removes and lists the entries of the description files
([29b](/spec/29b-description-file-command.md), D521). Its help:

```text
Write the description of a part in its description file, in
docs/ikarita/descriptions/. No code file changes.

Usage: ikarita describe <part> <text> [--by <writer>] [--dry-run] [--json]
       ikarita describe <part> --remove [--dry-run] [--json]
       ikarita describe --stale | --import | --prune [--dry-run] [--json]

The first sentence says what the part does for the app: the map shows it
on the box. The entry keeps the text, its writer, the time and a hash of
the code, so the map can say that the code changed after the text. Run
the command again with the same text when it still fits the new code.
Commit the file with your change; the hook updates the map.

Arguments:
  part             The path of its file or folder from the root, or its
                   stable name (from its page in docs/ikarita/)
  text             The description, at most 2000 bytes; - reads it from
                   standard input

Options:
  --by <writer>    Who wrote the text: <tool>/<model> for an agent. In a
                   terminal, the default is human:<your name in git>;
                   with no terminal, it is required
  --remove         Remove the description of the part
  --stale          List the texts whose code changed after them
  --import         Copy each doc comment of a part with no entry into the
                   description files; no code file changes
  --prune          Remove each entry whose part is not on the map
  --dry-run        Write nothing; print what would change
  --json           Print the result as one JSON document
  -h, --help       Show this help

Exit codes: 0 success, 2 an error.

Examples:
  ikarita describe src/pay.ts 'Pays an order with the card of the user.'
  ikarita describe src/pay.ts - --by claude-code/claude-opus-5-5 < text.md
  ikarita describe --stale
```

# ikarita share and ikarita unshare

[Sharing: the commands](/spec/14c-share-commands.md) owns the steps, the
request, the outputs and the messages. This is the reference.

| Command, option | Rule |
| --- | --- |
| `share [position]` | The position text of the common rules; the link opens there (D81). |
| `--days <n>` | 1 to 90; default 30 (D85). |
| `--service <address>` | The share service; default `https://ikarita.dev`, or `IKARITA_SHARE_SERVICE`; the option wins (D87, D88). |
| `--since <revision>` | The compared point, as `open` (`13a`). |
| `--list` | Lists the shares of this computer that did not stop; no network, no repository. It cannot go with a position, `--days`, `--service` or `--since`. |
| `--json` | The result `share` or `shares`. |
| `unshare <link or identifier>` | Deletes the share now; no repository (D85). |
| `unshare --json` | The result `unshare`. |

Exit codes: 0 when the link is made, the list is printed, or the share is
deleted or already stopped; 2 for each error of `14c`, with nothing
shared. Help texts:

```text
Send a locked snapshot of the map to a share service and print a link.

Usage: ikarita share [position] [--days <n>] [--service <address>]
                     [--since <revision>] [--json]
       ikarita share --list [--json]

The snapshot is what "ikarita open" shows now. It is locked on this
computer, and the key is only in the link. Each person who has the
complete link can open the map until the link stops.

Arguments:
  position              Where the link opens: the text after # in the
                        address of the map

Options:
  --days <n>            The link stops after n days, 1 to 90 (default: 30)
  --service <address>   The share service (default: https://ikarita.dev,
                        or the variable IKARITA_SHARE_SERVICE)
  --since <revision>    Compare with this commit in the change view
  --list                List the shares of this computer that did not stop
  --json                Print the result as one JSON document
  -h, --help            Show this help

Exit codes: 0 the link is made, 2 an error (nothing was shared).

Examples:
  ikarita share
  ikarita share 'view=impact&open=crate:shop-api' --days 7
  ikarita share --list
```

```text
Delete a shared link now.

Usage: ikarita unshare <link or identifier> [--json]

Only the computer that made a share has its delete key. It needs no git
repository.

Options:
  --json      Print the result as one JSON document
  -h, --help  Show this help

Exit codes: 0 the share is deleted or already stopped, 2 an error.

Examples:
  ikarita unshare 3q2-7wAAAAC-ASNFZ4mrzQ
  ikarita unshare 'https://ikarita.dev/s/3q2-7wAAAAC-ASNFZ4mrzQ#k=...'
```

# ikarita hooks

`ikarita hooks` makes the git hooks that git uses in this repository run
ikarita. It is the one command that writes into a shared folder of hooks
(D188, D189). [Freshness: the setup](/spec/11b-freshness-setup.md),
"The command hooks", owns what it does; the JSON result and the messages
are in [The commands: JSON and messages](/spec/10d-commands-output.md).
It needs a repository, uses no network and asks no question. It exits 0
when each event calls `ikarita hook` after the run, 1 when a person must
add a line that it printed, 2 on an error. Its help:

```text
Add the git hooks of ikarita where git looks for hooks, so that the map
updates at each commit.

Usage: ikarita hooks [--json]

Without core.hooksPath, git uses .git/hooks of this clone, and ikarita
writes its hooks there by itself. With core.hooksPath, git uses the
folder that the setting names, and ikarita writes there only when you run
this command:

- A folder outside this repository, for example ~/.githooks for all your
  repositories: it writes the four hooks of ikarita there. A hook that is
  already there moves to before-ikarita/ in that folder and still runs.
  In a repository with no map of ikarita, the hooks do nothing.
- A folder inside this repository, or a hook manager (husky, lefthook,
  the pre-commit framework): it writes nothing. It prints the line to add
  to each hook. Add it in a commit that a person reviews.

A second run changes nothing. To remove the hooks, delete each hook file
whose second line starts with "# Written by ikarita", then move each file
of before-ikarita/ back to its place.

Options:
  --json      Print the result as one JSON document
  -h, --help  Show this help

Exit codes: 0 each hook runs ikarita, 1 add the lines that it printed,
2 an error.

Examples:
  ikarita hooks
  ikarita hooks --json
```

# ikarita hook

`ikarita hook <event>` is only for the hook scripts that ikarita installs,
and for the lines that a repository with its own folder of hooks adds
(D121). [Freshness: the hooks](/spec/11a-freshness-hooks.md) owns it: the events, the tree
that it reads, its lines and its failures. It takes `--json` (D57); the
result is in [The commands: JSON and messages](/spec/10d-commands-output.md).
It always exits 0, also for an unknown event or a wrong argument, so it
never stops a commit (D73). Another word than the four events, or no
word, does nothing and prints nothing (with `--json`, the result with
that word or null as `event`). Run by hand with no `GIT_INDEX_FILE`, it
uses the index of `git rev-parse --git-path index`. At `pre-commit` it
also writes the block of `AGENTS.md` (D340) and prints the notes of the
changed parts with no description (D341), as `map` does (`10b`, `11a`).
Its help:

```text
Only for the git hooks that ikarita installs. Do not run it yourself.

Usage: ikarita hook <event> [arguments of git] [--json]

Events: pre-commit, pre-merge-commit, post-commit, post-merge.
It always exits 0, so it never stops a commit. To write the map yourself,
run "ikarita map".

After a merge, a cherry-pick or a revert, the hook can replace the new
commit with the same commit plus the map. To undo that merge or pick,
reset to ORIG_HEAD (after a merge) or, right after it, to HEAD@{2}.
HEAD@{1} is the replaced commit, not the commit before. The reflog entry
names the commit to reset to.
```

The last paragraph is the undo of [Freshness: replacing a commit](/spec/11e-freshness-replace.md),
"The undo" (audit of M2, finding 11).

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D58, D60 | ikarita skill |
| D61 | ikarita open |
| D70, D121 | ikarita open (step 2); ikarita hook |
| D57, D73 | ikarita hook |
| D81 | ikarita open; ikarita share and ikarita unshare |
| D82 | ikarita open (`--out`) |
| D85, D87, D88 | ikarita share and ikarita unshare |
| D89 | ikarita open |
| D108 | ikarita open (the browser on macOS and Linux) |
| D168 | ikarita open, ikarita share (the help names `Share position`) |
| D192 | ikarita open (step 1, step 8, `--out`, `--service`, the help); ikarita share (the help names the text after `#`) |
| D188, D189, D190 | ikarita hooks |
| D340, D341 | ikarita hook (`pre-commit`) |
| D497 | ikarita open (the note `map-older` and the `<meta>` of an older committed map) |

# Related

- [The commands: the common rules](/spec/10a-commands.md)
- [The commands: map and check](/spec/10b-commands-map-check.md)
- [The commands: JSON and messages](/spec/10d-commands-output.md)
- [The core: the map data](/spec/07a-core-map.md)
- [The core: the change](/spec/07c-core-change.md)
- [The interactive page](/spec/12a-interactive-page.md)
- [The position](/spec/12f-page-position-keys.md)
- [The compared point](/spec/13a-compared-point.md)
- [The age of a description](/spec/13b-description-age.md)
- [Sharing](/spec/14a-sharing.md)
- [Sharing: the commands](/spec/14c-share-commands.md)
- [Freshness: the hooks](/spec/11a-freshness-hooks.md)
- [Freshness: the setup](/spec/11b-freshness-setup.md)
- [The skill](/spec/15-skill.md)
