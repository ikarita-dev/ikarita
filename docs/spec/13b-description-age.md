---
type: Spec
title: "ikarita v0 spec — the change view: the age of a description, and the snapshot"
description: "Specifies how the tool finds when the description of a part last changed and how many commits changed the part after that, the words of the card, how the tool keeps this fast, and what a snapshot holds of the change view."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-28T07:07:10+09:00" }
---

This file specifies the age of a description: when the description of a
part last changed, and how many commits changed the part after that (D53).
It gives the git calls, the special cases, the words of the card, and how
the tool keeps `open` fast. It also lists what a snapshot holds of the
change view.

The age is only in the interactive page and in a snapshot, never in the
committed map (D69). The mark "description not updated" is in
[The core: the change](/spec/07c-core-change.md). The compared point is in
[The change view: the compared point](/spec/13a-compared-point.md), which
also gives the form `git -C <top> …` of each git call.

# Which parts have an age

- A code part with a description has an age.
- A code part with no description has no age. The card says "no
  description in the code" (D52).
- A data store has no age: its facts describe it (D52).
- In a repository with no commit, each description is "changed, not
  committed".

# The lines of a description

The description of a part has one or two texts: `docComment` and
`manifestDescription` ([The content of a part](/spec/02b-part-content.md)).
Each text that is not null has a range: its file (`place.path`), its first
line (`place.line`) and its last line (`lastLine`), in the working folder.
A text with no `place.line` gives the state `unknown`.
The reader gives `lastLine` (`Text.lastLine` of
[The content of a part](/spec/02b-part-content.md)): the last line of the
doc comment, or of the value of `description` in `Cargo.toml`.

# Changes that are not committed

For each range, the tool first checks its file against `HEAD`. The tool
has the list of `git status` of the working folder (`13a`).

1. The file is not in that list: the range at `HEAD` is the same range.
2. The file is new (`A` in the index, or `??`): the description is
   "changed, not committed".
3. The file is the new path of a rename (`R` in the index; the entry of
   `git status -z` also gives the old path): run
   `git diff -M -U0 --inter-hunk-context=0 --no-relative --no-color --no-ext-diff --no-textconv HEAD -- <old path> <new path>`.
   When git shows the pair as a rename, read its hunks as in step 4, and
   the range at `HEAD` is in the old path. When git shows the old path as
   deleted and the new path as new, the text of the description can
   differ: the description is "changed, not committed". An old path that
   is not UTF-8 is read as a new file.
4. Else (also a copy `C`, a type change `T` and a conflict `U`) run
   `git diff --no-renames -U0 --inter-hunk-context=0 --no-relative --no-color --no-ext-diff --no-textconv HEAD -- <path>`.
   Read each hunk header `@@ -a[,b] +c[,d] @@` (a missing count is 1).
   For the range [f, l] of now:
   - A hunk with d > 0 whose lines c to c + d − 1 overlap [f, l], or a
     hunk with d = 0 and f ≤ c < l (lines removed between two lines of the
     range): the description is "changed, not committed".
   - Else the range at `HEAD` is [f + s, l + s], where s is the sum of
     b − d of the hunks that end before f (c + d − 1 < f when d > 0;
     c < f when d = 0).

When one range of a part is "changed, not committed", the whole
description is. Else the tool uses the ranges at `HEAD` below. When a
`git diff` of this section fails, the state is `unknown`. The options of
each call that this file names are in the introduction of `13a`.

# When the description last changed

One call for each part, with one `-L` for each range at `HEAD`:

```text
git log --no-show-signature --no-color -n 1 --no-patch --format=%H%x20%at -L<f>,<l>:<path> [-L<f>,<l>:<path>] HEAD --
```

- It prints one line: the full commit and the author time in seconds
  since 1970, UTC. The tool reads only the output lines that match
  `^[0-9a-f]{40,64}( |$)`, and ignores each other line. With several `-L`, `-n 1` gives the newest commit that
  changed any of the ranges.
- `git log -L` follows the lines through each earlier change and through
  a rename of the file (verified: a file renamed after the last change of
  its doc comment gives the commit of that change, not the rename).
- For a description that never changed since its file was added, it gives
  the commit that added the file.
- **The date** is the author date of that commit, in UTC, `YYYY-MM-DD`.
  The author date is the day when the text was written; a rebase changes
  the committer date and keeps the author date (D141).
- **A shallow clone.** When the commit is one of the commits listed in the
  file `git rev-parse --git-path shallow` (the oldest commits of the
  clone), the true change can be older. The card then says "on or before"
  (verified: in a clone with `--depth 5`, a doc comment that never changed
  since the first commit gives the oldest commit of the clone).

# How many commits changed the part after that

For a commit C of the step above:

- For a module written inside a file: the lines of its `span`, mapped to
  `HEAD` as the ranges above (each end by the hunks before it):

  ```text
  git log --no-show-signature --no-color --no-patch --format=%H -L<first>,<last>:<path> C..HEAD --
  ```

  The count is the number of output lines that match
  `^[0-9a-f]{40,64}( |$)`; each other line is ignored. When C is `HEAD`, the count is 0
  with no call, because git refuses an empty list of commits here. A commit that only moves the
  module (lines added above it) does not count (verified).
- For each other code part: the files are its `files`, plus the file of
  each range of its description when it is not in `files` (so a Go module
  also counts the file of the doc comment of its root package):

  ```text
  git rev-list --count C..HEAD -- <file> [<file> …]
  ```

  The count is the printed number. A file of the part that is not in
  `HEAD` does not count: a new file (`A` in the index, or `??`) is left
  out, and the new path of a rename that git shows as a rename counts by
  its old path at `HEAD`. A span whose file is new, or whose `git diff`
  failed, gives the state `unknown`. A merge counts as `git rev-list` counts it with
  its default history simplification.

The commit C itself never counts. A change inside a part inside it does
not count: the card of that part has its own age.

# The words of the card

| Case | Words |
| --- | --- |
| an age | `Description last changed on <date> (commit <short>). <count words>` |
| an age, shallow clone | `Description last changed on or before <date> (commit <short>, the oldest commit in this clone). <count words>` |
| changed, not committed | `Description changed, not committed.` |
| the git calls failed | `The age of the description is not known.` |
| the page was written before git answered (D1090) | `The age of the description was not ready for this page.` |

`<count words>`: `No commit changed this part after that.`, `1 commit
changed this part after that.`, or `<n> commits changed this part after
that.` `<short>` is the first 7 digits of the commit. The card shows the
full commit on the pointer. Example:

```text
Description last changed on 2026-11-02 (commit abc1234). 4 commits changed this part after that.
```

All dates of the page and of a snapshot are calendar dates in UTC,
`YYYY-MM-DD`, so each person who opens a snapshot sees the same text (D141).

# Keeping `open` fast

A repository with 500 commented files needs 1 000 git calls for its ages,
and one with 5 000 files needs 10 000. The page does not wait for them.

The tool:

1. Runs the calls of the ages at the same time as the export and the
   reading of the compared map.
2. Runs at most as many git calls at the same time as the computer has
   cores, and at most 8. In the background of the local server (below), at
   most half of that number.
3. Stops a git call after 10 seconds: each call of this file, also
   `git diff` and the call of `HEAD`. The age of that part is then "not
   known". A failure of a call never stops `open` or `share`; when the
   call of `HEAD` fails, each age is "not known".
4. Keeps the results for one `HEAD` in
   `<common>/ikarita/cache/<tool version>/ages-<HEAD>.json`, after the line of
   its code (13a, "Who wrote a kept file"):

   ```text
   { "cache": 1, "tool": "<tool version>", "head": "<full commit>",
     "ages": [
       { "ranges": [ { "path": "<path>", "first": <n>, "last": <n> } ],
         "files": [ "<path>" ] | null,
         "span": { "path": "<path>", "first": <n>, "last": <n> } | null,
         "commit": "<full commit>", "time": <seconds since 1970, UTC>,
         "oldest": <true | false>, "after": <n> } ] }
   ```

   - `ranges`: the ranges of the description at `HEAD`, in the order of
     the `-L` of the call. `files`: the files of the count, in byte order,
     for each part that is not a module written inside a file; else null.
     `span`: the span at `HEAD` of a module written inside a file; else
     null. Exactly one of `files` and `span` is not null.
   - `commit`, `time`, `oldest` and `after`: the result, with the meaning
     of "The data of the ages". Only an age with `state` `committed` is
     kept.
   - The entries are sorted by `ranges` (path, then first, then last).

   An entry is used when its `ranges`, and its `files` (or `span`), are
   equal to those of the part. So a second `open` at the same `HEAD` runs
   only `git diff` for the files with changes that are not committed. The
   tool keeps at most 5 files `ages-*.json`; it deletes the oldest by
   modification time, in all version folders. The rules of a cache file of
   `13a` apply: an invalid file is ignored and made again, a write is a
   rename, a read sets the modification time to the time of the read.
   Two parts with the same `ranges` and `files` (or `span`) have one
   entry (for example a Rust module that names its own file again with
   `#[path]`).

## The local server asks later

**(D974)** The page of the local server ([23b](/spec/23b-local-server.md))
needs an age only in the card of one part, and for a shared map. So
`ikarita open` starts no call of the sections "When the
description last changed" and "How many commits changed the part after
that" before the page opens, in a terminal and with no terminal (`23c`).
`open --out`, `share` and `describe --import` need all ages at once, and wait
for them.

**(D1090)** `open` with no terminal also writes the page as a file. It writes the
file when the browser has the page, with the ages that are known then; each other
age says `The age of the description was not ready for this page.`, because "not known" is only
for an age that git cannot give. When the server made all ages
(rule 3), it writes the file again with them. When no server continues, the file is all
that the person gets: the tool then makes all ages before it writes the file.

1. The tool compares the descriptions with `HEAD` at the start ("Changes that
   are not committed"), at the same time as the map. The ages are the ones of
   this moment, also when a file changes later. The data of the page has the
   ages that need no call: not committed, not known, and the ones of the
   cache.
2. A card of a part whose age is not in the data shows its texts at once,
   and an empty place of three lines for the age, so that the rest of the card
   does not move. The page asks
   `GET /age/<part>`, one time for each part. The answer is the item of "The
   data of the ages", or `null` for a part with no age. After 0.7 seconds the
   line says `Asking git when this description last changed…`. When the
   server stopped, it says `The age of the description is not known.`
3. The server makes the missing ages by itself, from 1 second after the page
   asks for the reasons of the changes (36a), which it does after its first
   picture. It runs at most half of the calls of rule 2 above, so a card that
   opens does not wait for them. A page that nobody opens starts no such
   work.
4. The button Share asks `GET /ages` first: all ages of the map that leaves
   the computer, so a shared map has the same ages as the one of `share`. The
   server then makes the missing ones with all calls of rule 2, beside the
   ones of the background that already run. After 0.7
   seconds the message says `Asking git when each description last changed. A
   large map can take a minute…`.
5. The server keeps the ages in the cache after each 200 new ones and at the
   end. When the server stops, its git calls stop too, and the next `open`
   asks for the rest.

`/age/<part>` answers 404 for a name that is not a part of the map. Both
routes need the key. The files `/age.js` and `/age.css` hold this part of the
page.

## The ages of an older `HEAD`

**(D974)** The cache is for one `HEAD`. After a new commit most ages are the
same. When there is no file for the new `HEAD`, the tool takes the newest
file of an older commit O, and keeps each entry of it when:

- O is on the first-parent line of `HEAD`; and
- no commit on this line after O, compared with its first parent, changes a
  file of the entry: a path of `ranges`, of `files` or of `span`; and
- `oldest` is false. The oldest commits of a shallow clone can change.

One call gives the changed files:

```text
git log --no-show-signature --no-color --first-parent -m -n 1000 --no-renames --no-relative --no-ext-diff --name-only -z --format=%x01%H%x20%P O..HEAD --
```

O is on the line when it is the first parent of the last commit of this
list. With more than 1 000 commits, or when O is not on the line (a rebase, an
amended commit, another branch), the tool tries the next file, then asks
git for all.

This gives the same ages as with no cache. At a merge, `git log -L` and `git
rev-list` go on over the first parent when it has the same content. Each
commit of the line has the same content of these files as its first parent, so
both calls go from `HEAD` to O and find there what the older calls found.
Two equal contents of O and `HEAD` are not enough: a commit can change a
description and a later one can take it back, and both count.

It was compared with the ages with no cache at 320 commits of five
repositories, one of them also as a shallow clone, in the order of a person who
works, changes the branch and goes back: all were the same.

## One pass for many ages

**(D1091)** Two calls for each part read the same history again and again. When
all ages are asked for and at least 50 of them are missing, the tool first reads the history one
time. It uses a result of this pass only when the rules below prove that git
gives the same one. Each other part gets its calls as before.

The calls, with the same clean environment and time limit; `<paths>` are literal
paths, at most 64 KB in one call:

```text
git log --no-show-signature --no-color -n 50000 --format=%H %at %P <HEAD> --
git diff-tree -r --numstat -z --no-renames … <no file> <HEAD> -- <paths of the ranges>
git config --get diff.renames
git diff-tree --stdin --always -r --root --no-renames --raw -z --no-abbrev … --
git diff-tree --stdin --always -r --root --no-renames -p -U0 --full-index --diff-algorithm=myers --no-indent-heuristic … -- <paths>
```

The last two calls read one line for each commit and each parent of it, for 1 000 commits
at a time. The tool reads the next 1 000 only when at least 50 parts still have no
answer. The last call has only the pairs that change a file of a range. When a call
fails, the pass stops, and git gets the parts that wait.

**The last change.** The tool goes from `HEAD` back, with the lines of the ranges, as `git log
-L` does. A commit with one parent that changes no range gives its lines to
the parent. At a merge, the first parent against which no range changes takes the
lines, and no other parent is read; with no such parent the merge is the change. So
until the first change there is only one line of commits. Git gets the part when:

- a commit adds a file of a range and also removes a file, so that it can be a
  new name (with `diff.renames=copies`, also when it changes another file);
- a hunk only removes lines, inside a range or beside it;
- git shows no hunks for the file: a binary file, or another type of file;
- a range ends after the last line of the file at `HEAD` (a filter of git can make the
  file of the working folder longer).

**The count.** The tool goes from `HEAD` to the commit of the last change and counts
each commit that changes a file of the count. At a merge it goes to the first parent
with the same files, and does not count the merge. This is the default simplification of
`git rev-list` when only one line is possible. Git counts when a merge has no such parent, and when
the line does not come to the commit. For a span, the pass proves only the count 0.

It was compared with the two calls for each part at about 1 000 commits: a merge history of 1 700
commits, two private applications, a shallow clone, and eight histories made by chance
with merges, new names, removed files and changes around the descriptions, two of
them with git 2.31. Of about 73 000 ages, all were the same but two: the last
change of a span was `HEAD`, and the calls then said "not known" because the rule for this case was missing.

## Measured

On a laptop, on 2026-12-26; other programs ran at some of the times. The generated
repositories have one comment in each PHP file and 404 commits.

| | 500 files | 5 000 files |
| --- | --- | --- |
| first `open` in a terminal, before | 2.7 to 3.3 s | 29.7 s |
| first `open` in a terminal, now | 0.5 to 0.9 s | 2.0 s |
| calls for the ages before the page opens, before and now | 1 000, 0 | 10 000, 0 |
| the age of one card, first time | 18 ms | 44 ms |
| all ages made in the background, after | 3 s | 24 s |
| `open --out` after a commit that changes one file, before | 2.8 to 6.4 s | - |
| `open --out` after a commit that changes one file, now | 1.0 to 1.1 s | - |
| calls for the ages after such a commit, before and now | 1 000, 2 | - |

The one pass (D1091) then made `open --out` with no cache faster, on 2026-12-28:

| `open --out`, no kept age | before | now |
| --- | --- | --- |
| 2 000 files, 401 commits | 7.0 to 8.4 s | 1.1 to 1.7 s |
| a history of 1 700 commits with 358 merges, about 450 ages | 5.1 s | 2.6 s |

With no terminal, on 2026-12-28, in a generated repository of 2 000 files with 401 commits
and no kept age: the page comes after 1.8 to 2.6 s, before after 7.3 to 10.3 s.

# The data of the ages

For the page and a snapshot, one item for each code part with a
description:

```text
DescriptionAge { part, state, commit, time, oldest, after }
```

- `state`: `committed`, `not-committed`, `unknown`, or `not-read` (D1090).
- `commit` (full), `time` (UTC, `YYYY-MM-DDTHH:MM:SSZ`), `oldest` (true in
  the case of a shallow clone) and `after` (the count): null unless
  `state` is `committed`.
- The list is sorted by `part`.

# What a snapshot holds of the change view

A snapshot is what the page of the developer showed at that moment
(D80, D89). Of this subject it holds, as data:

- the commit of `HEAD`, and whether the working folder had changes that
  are not committed;
- the compared point: its case (look, parent, since, or a case with
  nothing to compare), its commit, the time of the look (case look), the
  text of `--since` (case since), and the message when its map failed;
- the change data of [The core: the change](/spec/07c-core-change.md),
  with the parts of the compared map that are removed;
- the ages of the descriptions, as they were at that moment (D89).

It does not hold the looks of the developer, and the page of a team member
never reads looks: the snapshot shows the two commits that the developer
compared (D80). The format is owned by
[Sharing: the snapshot and the link](/spec/14a-sharing.md).

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D52 | Which parts have an age |
| D53 | The whole file |
| D69 | The introduction |
| D80, D89 | What a snapshot holds of the change view |
| D141 | When the description last changed; The words of the card |
| D974 | The local server asks later; The ages of an older `HEAD` |
| D1090 | The local server asks later |
| D1091 | One pass for many ages |

# Related

- [The content of a part](/spec/02b-part-content.md)
- [The core: the map data](/spec/07a-core-map.md)
- [The core: the change](/spec/07c-core-change.md)
- [The interactive page: the card](/spec/12e-page-card.md)
- [The change view: the compared point](/spec/13a-compared-point.md)
- [Sharing: the snapshot and the link](/spec/14a-sharing.md)
- [The local server](/spec/23b-local-server.md)
