---
type: Spec
title: "ikarita v0 spec — the change view: now, the looks and the compared point"
description: "Specifies the map of now, the record of the looks, how the tool chooses the compared point, the words that the page shows for it, how the tool makes the map of a commit, and the cache of these maps."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-29T21:11:00+09:00" }
---

This file specifies the two points in time that the change view compares:
"now", and the compared point. It gives the record of the looks, the rule
that chooses the compared point, the words that the page shows, how the
tool makes the map of a commit, and the cache.

What the core calculates from the two maps is in
[The core: the change](/spec/07c-core-change.md). The age of a description
is in [The change view: the age of a description](/spec/13b-description-age.md).
The page draws the words of this file (see
[The interactive page: the views and the marks](/spec/12c-page-views.md)).

Each git call of this file runs as `git -C <top> …`, where `<top>` is the
root folder of the worktree (`git rev-parse --show-toplevel`). The tool
reads git only with the `git` command. It needs git 2.31 or later
(`--path-format=absolute`); the commands check the version (see
[The commands: the common rules](/spec/10a-commands.md)).

The output that the tool reads never depends on the git setting of the
person. Each call of this file and of `13b` names the options that its
output needs: `git log` gets `--no-show-signature --no-color`; `git diff`
gets `--no-renames` (or `-M`), `--inter-hunk-context=0` and
`--no-relative`; `git status` gets `--renames`. Each call that takes a
path runs with `GIT_LITERAL_PATHSPECS=1` and `GIT_GLOB_PATHSPECS`,
`GIT_NOGLOB_PATHSPECS` and `GIT_ICASE_PATHSPECS` set to `0`, so that a
path is never an option and never pathspec magic, and never matches
another file; `git status` sets the four to `0` and writes its own magic.
The calls are the functions of `ikarita-git` in `history.rs`. They never
write the index of the person ([The commands: the common rules](/spec/10a-commands.md)).

# Now

- "Now" is the map of the tree that the command reads
  ([The words](/spec/01b-words.md)); for `open` and `share`, the working
  folder at the moment of the command: the tracked files and the files that git does not track and
  does not ignore, with their content at that moment, also the changes
  that are not committed (D89). The list of files is the list of the
  working folder of [The reader boundary](/spec/03a-reader-boundary.md).
- `HEAD` is `git rev-parse --verify --quiet HEAD^{commit}`. In a
  repository with no commit, it fails: then there is no `HEAD`, no look
  and no compared point.
- **Changes that are not committed.** The working folder has them when
  this call prints at least one entry:

  ```text
  git status --porcelain=v1 -z --untracked-files=all --renames --ignore-submodules=all -- ':/' ':(top,exclude,literal)docs/ikarita'
  ```

  `:(top,exclude,literal)docs/ikarita` is the long form of
  `:/!docs/ikarita`; `literal` keeps the name of the folder from being a
  pattern.

  It reports changes in the index and in the working folder, and the
  files that git does not track and does not ignore, in the whole
  repository, from any folder. Submodules do not count: they are not in
  the list of files. `docs/ikarita/` does not count: it is the committed
  map, which the tool writes, and it never changes the facts.
- The page and a snapshot say "includes changes that are not committed"
  when this is true (D89). This call is the one definition of "changes
  that are not committed" for each command (`open`, `share`) and for a
  snapshot.

# The looks

The default compared point is the last time the owner looked (D8). The
tool records each look in the file `<common>/ikarita/looks`, where
`<common>` is `git rev-parse --path-format=absolute --git-common-dir`.
All worktrees of one clone have the same `<common>`, so they share the
looks. The file is inside the git folder, so it is never in a commit
(D69). Each clone has its own looks.

## The format

After the line of its code ("The kept files"), the file has:

```text
ikarita looks 1
<commit> <time>
<commit> <time>
```

- The first line is exactly `ikarita looks 1`.
- Each other line is one look: the full commit of `HEAD` (40 or 64
  lowercase hexadecimal digits), one space, and the time of the look in
  UTC, in the form `YYYY-MM-DDTHH:MM:SSZ`. Each line ends with LF.
- The newest look is last. Each commit is in at most one line.
- At most 200 looks.
- A line that does not have this form is ignored, and is not written
  again. When the first line is not the header, the tool reads no look,
  and the next record writes a new file with the header. A commit in
  more than one line keeps its last line.
- The file holds no path, no name of a branch and no name of a person.

## When a look is recorded

| Command | Records a look | Reason |
| --- | --- | --- |
| `open` (with or without a position, `--since` or `--json`) | yes | The page goes to the browser of the developer. |
| `open --out <file>` | no | The page goes to a file for other people (D82). The developer did not look. |
| `share` | no | A share is for a team member. To share must not change what the developer's next `open` compares with (D138). |
| `map`, `check`, `skill`, `unshare`, the hook | no | No page. |

- The tool records the look after it wrote the page, and after it chose
  the compared point of that page. So the look of this `open` never
  changes the comparison of this `open`.
- It records the look also when the browser cannot be opened and the tool
  prints the path of the file: the developer opens the file.
- In a repository with no commit, there is no look.
- One library function records a look; `open` calls it, and the tests of
  the looks call it directly.

## How a look is written

The write must not lose a look or break the file, also with two runs at
the same time in two worktrees.

1. Make the folder `<common>/ikarita/` when it does not exist.
2. Open or create `<common>/ikarita/looks.lock`, and take an exclusive
   lock on it (`flock`). Try again each 50 ms for at most 2 seconds.
3. Read `looks`, if it exists. Remove the line with the commit of this
   look, if there is one. Add this look at the end. Keep the last 200
   looks.
4. Write the result to a new temporary file ("The kept files"), flush
   it to the disk, and rename it to `looks`. A rename replaces the file in
   one step, so a reader sees the old file or the new file, never a part.
5. Release the lock. The lock file stays.

A failure of any step never stops `open`. When the lock is still taken
after 2 seconds, the reason is `the file of the looks is locked by
another run`; when a file or a folder cannot be written, it is
`<path> cannot be written (<message of the system>)`, with no
`(os error <n>)`. The tool writes one line to standard error, and `open`
exits as if the look was recorded:

```text
ikarita: could not record this look (<reason>). The next open compares as if this look did not happen.
```

# The compared point

## The default rule

1. When there is no `HEAD`: there is no compared point. Case "no commit".
2. Read the looks. Skip each look whose commit is `HEAD`. The compared
   point is the commit of the newest other look that is an ancestor of
   `HEAD`. Case "look". A look that is not an ancestor (for example after
   a rebase or on a different branch), and a look whose commit no longer
   exists (for example after a rebase and a garbage collection) or names
   no commit, is skipped. The tool finds the ancestors with at most three
   git calls, whatever the number of looks (audit of M3, finding 5):
   1. `git rev-list --no-walk --ignore-missing <commit>…`, with the
      commits of the looks: a look whose commit it does not print as
      itself does not exist.
   2. `git merge-base --octopus --all HEAD <commit>…`, with the commits
      that exist: the bases, each a common ancestor of `HEAD` and of each
      of these commits. Exit 1 with no output: there is no base.
   3. `git rev-list HEAD --not <base>…`: the ancestors of `HEAD` that
      are not ancestors of a base.

   A commit of a look is an ancestor of `HEAD` exactly when step 3
   prints it or it is a base: an ancestor of a base is also a descendant
   of that base, so it is that base. When git ends the walk of step 3
   late (commit dates out of order), it prints only more ancestors of
   `HEAD`. So the result is the result of one
   `git merge-base --is-ancestor <commit> HEAD` for each look, from the
   newest, with no call for each look (tested with 200 looks).
   With no look left after the skip of `HEAD`, there is no call.
3. When no look is chosen: the first parent of `HEAD`,
   `git rev-parse --verify --quiet HEAD^1^{commit}`. Case "parent". In a
   merge commit, this is the commit of the branch that received the merge.
4. When `HEAD` has no parent: there is no compared point. Case "first
   commit", or case "shallow" when
   `git rev-parse --is-shallow-repository` prints `true` (the parent is
   not in this clone).

`HEAD` is an ancestor of itself. Step 2 skips `HEAD` itself for this
reason.

When the call of `HEAD`, of the parent or of `--is-shallow-repository`
fails (not exit 1 of `rev-parse --verify --quiet`, which means "no such
commit"), the command stops with `git-failed`, as for each other git call
of a command. A failure of a call of step 2 (each exit of
`merge-base` other than 0 and 1, or a failure of `rev-list`) only skips
the looks.

These cases follow from the rule:

- **Two `open` with no new commit.** The first `open` at `HEAD` = C2
  compares with the look at C1, and records the look C2. The second `open`
  skips the look C2, because it is `HEAD`, and again compares with C1. The
  change view does not become empty when the developer opens the page
  again (D138).
- **The last look was at `HEAD`, and the working folder changed since.**
  The rule is the same: the compared point is the newest look at an older
  commit. The page shows what changed since that commit, with all the
  changes that are not committed. The tool does not compare with `HEAD`,
  because the developer often runs `open` again to see the new work of an
  agent, and the work committed since the earlier look must stay marked.
  To see only the changes that are not committed, the developer runs
  `ikarita open --since HEAD` (D138).
- **A new commit after a look.** The look at the old `HEAD` is now an
  ancestor of `HEAD`, so it is the compared point.

## `--since <revision>`

`open --since <revision>` and `share --since <revision>` choose the
compared point. Case "since".

1. Run `git rev-parse --verify --quiet --end-of-options <revision>^{commit}`.
   It accepts each revision that git accepts: a commit, a short commit, a
   branch, a tag, `HEAD~3`, `main@{yesterday}`.
2. Exit 0: the printed commit is the compared point. It can be any commit:
   `HEAD` itself (then only the changes that are not committed show), an
   ancestor, or a commit of a different branch.
3. Else (each exit that is not 0, also 128) the command stops with
   exit 2, writes no page and records no look:

   ```text
   ikarita: --since "<revision>" is not a commit of this repository.
   ```

`--since` does not read the looks.

## The words

The page shows one line for the compared point at the start of the change
view. `<short>` is the first 7 digits of the commit. `<date>` is the date
in UTC, `YYYY-MM-DD`, of the time of the case: for look, the time of the
look; for parent and since, the author date of that commit
(`git log -1 --format=%at <commit>`). The page shows the full commit and
this time, as `YYYY-MM-DDTHH:MM:SSZ`, when the pointer is on the line.
When that `git log` fails, the time is null (`time` of the snapshot):
the words of parent and since have no date, and the page shows only the
full commit on the pointer.

| Case | Words |
| --- | --- |
| look | `Compared with <short>, your last look on <date>.` |
| parent | `Compared with <short>, the parent of HEAD. No earlier look at an older commit of this branch.` |
| since | `Compared with <revision> (<short>).` |
| first commit | `Nothing to compare: HEAD is the first commit.` |
| shallow | `Nothing to compare: the parent of HEAD is not in this clone (a shallow clone).` |
| no commit | `Nothing to compare: the repository has no commit yet.` |
| the map of the compared point failed | `No change to show: the map of <short> could not be made. <message>` |

- In the cases look, parent and since, when the working folder has changes
  that are not committed, the line goes on:
  `The map of now includes changes that are not committed.`
- `<revision>` is the text that the developer gave. The page shows it as
  text.
- **(D1134)** When this text is the number of the compared commit, also a
  short one, the words are only `Compared with <short>.` A full commit number
  in a longer text, for example before `~2`, has its first 7 digits.
- The map of a comment ([37a](/spec/37a-pull-request-comment.md)) names the
  branch that gets the change: `Compared with main (d92992e).`
- `<message>` is the one-line message of the error (see "When the old tree
  cannot be read").

# The map of the compared point

The core exports the tree of the compared commit to a temporary folder and
runs the readers there, with the same tool. So the comparison never
depends on an older committed map or on an older version of the tool, and
it works for a commit made before ikarita was installed.

## The export

The export is one function of the crate `ikarita-git`. The hook uses the
same function for the index ([Freshness: the hooks](/spec/11a-freshness-hooks.md)).
It sets `GIT_INDEX_FILE` only to its own temporary index, as an absolute
path; it never sets or removes it for the index of the worktree. Each call
turns the programs of the repository off (below).

1. Make a new folder `<tmp>` in the temporary folder of the system
   (`$TMPDIR` when it is absolute and its real path is outside the real
   path of the worktree, else `/tmp`), named `ikarita-<16 random hexadecimal digits>`, mode 700.
   It is never inside the repository: a `cargo` command in an exported
   tree inside the repository could find the `Cargo.toml` above it.
2. `GIT_INDEX_FILE=<tmp>/index git read-tree <commit>`. The path must be
   absolute: git reads a relative `GIT_INDEX_FILE` from the root of the
   worktree. The index of the worktree does not change.
3. `GIT_INDEX_FILE=<tmp>/index git ls-files -z --stage`. Keep the entries
   of stage 0 whose mode is `100644` or `100755`: the regular files. A
   symbolic link (`120000`) and a submodule (`160000`) are not exported
   and are not in the list of files (`03a`).
4. Find the filters of the git configuration:
   `git config -z --name-only --list`. The name of a filter is the text
   between `filter.` and the last `.`, as bytes: it can be empty, hold `=`
   or `.`, or be no valid UTF-8.
5. `GIT_INDEX_FILE=<tmp>/index GIT_LFS_SKIP_SMUDGE=1 git <off> checkout-index -z --stdin --prefix=<tmp>/tree/`,
   with the paths of step 3 on standard input, each ending with a NUL
   byte, without the files that are not written (below). `<off>` sets, for each filter name N of step 4, `filter.N.smudge` and
   `filter.N.process` to an empty value, and also `filter.N.required` to
   `false` when N is `lfs`. A different filter that is required stops the
   export, because its files would be wrong.
6. The tree is the root folder `<tmp>/tree` and the paths of step 3,
   sorted in byte order. The readers run on it as on the working folder
   ([The core: the map data](/spec/07a-core-map.md)).

The export turns off each filter of the user's git configuration, so that
no program of the user runs and no network is used (D59). So the bytes of
a file are the bytes of the commit, with the line-end conversion of
`.gitattributes` (it is not a filter). For Git LFS, the file is the
pointer file: the hash of a Git LFS pointer is the `oid` that the pointer
names, which is the SHA-256 of the content in the working folder (`07a`).
So a file that did not change has the same hash in the two maps.

A filter other than `lfs` with `required = true`: git stops, because the
filter has no command. The export fails, and the compared map cannot be
made: the page shows the case "the map of the compared point failed",
with the message of git (see "When the old tree cannot be read"). A filter
that is not required and that is turned off can give bytes that are not
the bytes of the working folder (for example an encrypted file): such a
file shows as changed.

## No program of the repository

The configuration in the git folder of a repository can name programs, and
git starts them also in a command that only reads (D59, D1078). Each call of
git that only reads turns them off:

- **The options.** `--config-env=<key>=<variable>`, not `-c <key>=<value>`:
  `-c` ends the key at the first `=`, which the name of a filter can have.
  This option exists from git 2.31, and it wins over each other setting.
- **The watcher of files.** `core.fsmonitor` gets an empty value. `false` is
  the name of a program for a git before 2.36.
- **The hooks.** `core.hooksPath` is `/dev/null`, and each `hook.<name>` of the
  configuration is off: git runs a hook also when it writes a temporary index.
- **The filters.** `clean`, `smudge` and `process` of each filter get an empty
  value, in the calls that compare the working folder or write files.
- **The network.** In a partial clone git gets a missing object from the
  remote, and the setting can name the program for it. `GIT_ALLOW_PROTOCOL=none`
  and `GIT_NO_LAZY_FETCH=1` stop it. Then the command stops with `git-failed`,
  which says how to get the old files.

A commit of the person is not in this rule: `git add` and `git commit` (Commit
in the card, and the hook `pre-commit`) run the hooks and the filters of the
person, as the `git commit` of the person does.

**A file with a filter (D1079).** With no filter, git compares the text of the
working folder with the filtered text of the commit, so it can name a file as
changed that is the same. ikarita takes the answer of the index then: when the
size and the time of the file are still those in the index, and the file is not
newer than the index, the file is as in the index, and the content of the index
decides (its letter, its lines). Git LFS and a line-end filter so give the same
map as before. One limit: a file that a program wrote again with no change counts
as changed until the next `git status` of the person. This is so for Git LFS too:
the hash of the map uses the pointer, but `comment --since` and Change take the list of
the changed files, and name the file (seen with a stand-in for Git LFS).

**A very large file (D1084).** A file over 20 MB in one of the two points has no
hunks (`core.bigFileThreshold=20m`): each of its lines counts as changed. Else
git and ikarita keep all its lines in memory.

## The files that are not written

A repository can have hundreds of megabytes of pictures, fonts and
documents, and no reader opens them. So the export makes an **empty file**
for each of them: its path stays in the list and in the tree, and the
content stays in git (D971).

1. The rule is the ending of the name, with no difference between upper and
   lower case. The list is complete:
   - pictures: `avif`, `bmp`, `gif`, `heic`, `ico`, `jpeg`, `jpg`, `png`,
     `psd`, `tif`, `tiff`, `webp`;
   - fonts: `eot`, `otf`, `ttf`, `woff`, `woff2`;
   - sound: `aac`, `aif`, `aiff`, `flac`, `m4a`, `mp3`, `ogg`, `opus`, `wav`;
   - video: `avi`, `m4v`, `mkv`, `mov`, `mp4`, `mpeg`, `mpg`, `ogv`, `webm`;
   - documents: `doc`, `docx`, `odp`, `ods`, `odt`, `pdf`, `ppt`, `pptx`,
     `xls`, `xlsx`;
   - archives: `7z`, `bz2`, `gz`, `rar`, `tgz`, `xz`, `zip`.
2. **Each other file is written**, also a large one and one with an ending
   that ikarita does not know. An SVG is written: it is a text, and a page
   can hold it as code. The size of a file is never a reason.
3. A file of the list is still written when git would change its bytes at a
   checkout, or could not write it: when `git check-attr` gives it an `eol`
   that is not `lf`, `ident`, `working-tree-encoding`, or a `filter` that is
   not `lfs`; and all of them when `core.autocrlf` or `core.eol` of the git
   setting changes the line ends. For Git LFS, the pointer file is the
   content in git.
4. Only the hash of the code of a part with a description needs the content
   of such a file (a folder part can hold pictures, `29a`). The tool reads it
   then with `git cat-file --batch`, for the files of these parts only.

To compare the content of these files in two maps, the tool uses the blob of
git and reads nothing (`07a`, "The files that no reader reads").

## The cleanup

- The tool deletes `<tmp>` and all files in it when it has the map of the
  commit, and also after each error.
- On `SIGINT`, `SIGTERM` and `SIGHUP`, the tool deletes `<tmp>` before it
  stops.
- When `open` or `share` starts, it deletes each folder `ikarita-*` in the
  temporary folder of the system that the user owns and whose modification
  time is older than 24 hours: a folder that a stopped process left. Only
  a name `ikarita-<16 lowercase hexadecimal digits>` counts, and only a
  real folder (a symbolic link is never followed). The temporary folder
  of the system and the user are those of a new temporary folder that the
  tool makes for this check (the rule of step 1 of "The export"), and
  deletes again.

## The cache

The core keeps the map of a commit in
`<common>/ikarita/cache/<tool version>/<commit>.json`, after the line of its
code ("The kept files"):

```text
{ "cache": 5, "tool": "<tool version>", "commit": "<full commit>",
  "map": <map data>, "content": [PartContent],
  "folders": { <stable name>: <folder> },
  "unread": [Unread] }
```

- `map` is the map data of [The map data](/spec/02c-map-data.md).
  `content` is the list of `PartContent` of `07a`. `folders` is the folder
  of each part that has one, for the removed rows of the list "Parts"
  (12d; `cache` 2, D751). `cache` 3 has the blobs of `07a` (D971). These three are all that the change needs from
  the compared map. `unread` has the manifests that cannot be read, for the
  entries of the description files (`cache` 4, 29a, D985), with the line and the
  reason (`cache` 5, D1012); the change needs them too (07c, D1013).
- The tool reads the file only when `cache` is 5, `tool` is its own
  version, `commit` is the commit of the name, the JSON is valid, and its
  map has the `format` of this version (a build from source can have the
  version of an older format, D543).
  Else it ignores the file, makes the map again and writes the file
  again.
- Writes: to a new temporary file ("The kept files"), then a rename. Two runs at
  the same time write the same content, so no lock is needed.
- A read sets the modification time of the file to the time of the read.
  After each write, when `<common>/ikarita/cache/` holds more than 50 files
  `<commit>.json` (in all version folders), the tool deletes the oldest of
  them by modification time. The files `ages-*.json` do not count: they
  have their own limit of 5 (`13b`). An empty version folder is deleted.
- Only a map that was made with no error is kept. The empty map of a
  commit with nothing to map is not kept. The map of now is never kept.
- **The map of the next compared point** (D1107). The look of an `open` is at
  `HEAD`, so the next `open` after a commit compares with this commit. When the
  page is there and all ages are known, the local server starts the tool one
  more time, and that run makes and keeps the map of `HEAD`, from an export as
  each other one. The map of now does not take its place, also in a clean
  working folder: a filter, a sparse checkout or a file that git was told to
  ignore can make it another map.
  - It does not start when the map is kept or when the tool can keep nothing.
  - It has a low priority and at most half of the parse children (03e). Nothing
    of it goes to the page or to the terminal.
  - It stops when the server ends, in any way, and when a request reads code
    (36b); after that request it starts again. It then ends its children and
    deletes its temporary folder first. Such a run keeps nothing: the next
    `open` makes the map, as before.
- A failure to read or to write the cache never stops the command.

## The kept files

The looks, the maps of commits and the ages (`13b`) are the kept files. A
person can get a complete git folder from somebody else, for example in an
archive, and that folder can hold anything in `<common>/ikarita/`. So (D1093):

- The tool reaches each kept file from the common git folder through the
  handle of each folder on the way (`openat`), and follows no symbolic link
  below it. The common git folder itself can be a link or be below one: a
  linked worktree, a submodule, a `.git` that is a file and a repository
  below a linked folder (`/tmp` on macOS) work as before.
- With a link in place of `ikarita/`, `cache/` or a version folder, the tool
  keeps no map and no age there, and `open` is slower. It says nothing: this
  is also so for a folder that the person linked. A look that cannot be
  recorded has its line (`look-not-recorded`).
- A temporary file has the name `.ikarita-<16 random hexadecimal digits>.tmp`
  and is made only when nothing has that name. A kept file has the mode 600.
- A read opens only a regular file, waits for nothing, and refuses a file over
  64 MB before the read. The tool keeps no larger file. The map of 10 000
  files has about 11 MB.
- The tool lists and deletes only in real folders.

### Who wrote a kept file

The tool believes only what the same user kept (D1103):

- **The secret.** The first run that keeps a file makes 32 random bytes in
  `<cache folder of the user>/ikarita/secret` (the cache folder of
  [the page file](/spec/10c-commands-open-skill.md)): a file with the mode 600
  in a folder with the mode 700, which no repository has. It is written to a
  temporary file, then linked to its name, so two first runs end with one
  secret. No output and no message shows it.
- **The code.** The first line of each kept file is its code: 64 hexadecimal
  digits of the HMAC-SHA-256, with the secret, of the path of the file from the
  common git folder and of all bytes after the line. The tool compares it in
  constant time, before it reads anything of the text.
- A file with no code or with another one counts as missing: the tool makes
  it again. So a false map, a false age and a false look of somebody else are
  never shown. This is also so for the files of a version before
  `0.1.0-alpha.49`: the first `open` after the update compares as if there was
  no look before.
- **With no secret** the run keeps nothing, believes nothing that is kept and
  says nothing: no `HOME`, a cache folder that cannot be read or written (the
  sandbox of an agent), a `secret` that is a link, or a cache folder inside the
  repository (its files can come from somebody else). The command does its
  work, only slower.
- A `secret` that is too short or that another user can read is deleted and
  made again; then the kept files are made again too.
- The secret does not protect from a program that this user runs: it can read
  the same files.

## When the old tree cannot be read

The old tree can need `go`, as the working folder does (D59). A manifest that
cannot be read is not such a case: the map is there, and the change view says
what it does not know (07c, D1013).

| Result in the old tree | What the tool does |
| --- | --- |
| `NothingToMap` (the commit has no Rust, Go or Wrangler file) | The map of the compared point is an empty map: each part of now is new. |
| `CommandFailed`, `SameStableName`, an internal error, or a failure of the export | No change data. The page shows the structure view and the impact view. The change view shows the case "the map of the compared point failed", with the message of the error, which names the commit. |

In each case, `open` and `share` do not stop and exit with 0. The tool
writes the message also to standard error, in the line of
[The commands: output and messages](/spec/10d-commands-output.md) (code
`compared-map-failed`):
`ikarita: no change to show: the map of <short> could not be made. <message>`.

# Commands and the git history

| Command | Reads the git history |
| --- | --- |
| `open`, `share` | yes: the looks, the compared point, the map of a commit, the age of a description |
| `map`, `check`, the hook | never (D69) |
| `skill`, `unshare` | never |

So a CI job that has only the last commit runs `check` with no change
(D69). `open` in a shallow clone works; the page then says what it cannot
compare (the case "shallow").

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D8 | The looks; The compared point |
| D59 | The export (no program of the user, no network); When the old tree cannot be read |
| D1078, D1079, D1084 | No program of the repository |
| D1093, D1103 | The kept files |
| D69 | The looks; Commands and the git history |
| D80 | The compared point (a snapshot keeps it, see the age file) |
| D82 | When a look is recorded |
| D89 | Now |
| D138 | When a look is recorded; The default rule |

# Related

- [The reader boundary](/spec/03a-reader-boundary.md)
- [The core: the map data](/spec/07a-core-map.md)
- [The core: the change](/spec/07c-core-change.md)
- [The commands: the common rules](/spec/10a-commands.md)
- [The commands: output and messages](/spec/10d-commands-output.md)
- [The interactive page: the views and the marks](/spec/12c-page-views.md)
- [The change view: the age of a description](/spec/13b-description-age.md)
- [Sharing: the snapshot and the link](/spec/14a-sharing.md)
