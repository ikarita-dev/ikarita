---
type: Part
title: "crate ikarita-git"
description: "Each call of git, as a typed function."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `ikarita-git`

# crate `ikarita-git`

- Kind: crate
- Output: library
- Code: [`crates/git/src/lib.rs`](../../../crates/git/src/lib.rs)

## What it does

The `description` in `Cargo.toml`: Each call of git, as a typed function.

The doc comment:

> Each call of git, as a typed function (16a). The tool reads git only
> with the `git` command (10a).
>
> Each call runs as `git -C <folder> …`, with the time limit of 60
> seconds (10a), with the environment that the caller gives, as git gave
> it (11a, "The start of each event"): in a hook, `GIT_DIR`,
> `GIT_INDEX_FILE`, `GIT_WORK_TREE` and the other variables of git stay,
> so that the tool reads the repository and the index of that hook. The
> only change is `LC_ALL=C`, which keeps the messages of git in English,
> so that the tool can read them.

## Entry points and pages

None.

## Uses

- [crate `ikarita-exec`](ikarita-exec.md) · exact · Cargo dependency, `use` line, path in the code, and 1 relation of a part inside · [`crates/git/Cargo.toml:11`](../../../crates/git/Cargo.toml#L11)

Indirect: 2 more parts, through the parts above.

## Used by

- [crate `ikarita`](ikarita.md) · exact · Cargo dependency, and 38 relations of parts inside · [`Cargo.toml:89`](../../../Cargo.toml#L89)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita("crate ikarita · library, binary")
  crate__ikarita_exec("crate ikarita-exec · library")
  crate__ikarita_git("crate ikarita-git · library"):::this
  crate__ikarita --> crate__ikarita_git
  crate__ikarita_git --> crate__ikarita_exec
  classDef this stroke-width:3px
```

## Inside

This part has 22 parts inside, 1 related part outside and 35 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-git::blob`](ikarita-git/blob.md) · The blob of one path in an index (11c, "The versions"): the hook changes the line of the version of the CI job file in the index, and never runs `git add` on it, so an unstaged edit stays unstaged. · uses 2, used by 0
- [module `ikarita-git::commit`](ikarita-git/commit.md) · The commit of one file from the page (29c, "Commit"; D525): what stops it before git runs, the commit of only that path, and why git refused. · uses 2, used by 0
- [module `ikarita-git::environment`](ikarita-git/environment.md) · The environment of each git call: a variable of git that holds a path gets an absolute path, because each call runs in another folder. · uses 0, used by 0
- [module `ikarita-git::error`](ikarita-git/error.md) · Says why a call of git gave no result, with the first line of its message. · uses 1, used by 0
- [module `ikarita-git::filtered`](ikarita-git/filtered.md) · The files under a clean filter (Git LFS, a line-end filter) in a comparison with the working folder (13a, D1079). · uses 5, used by 0
- [module `ikarita-git::hooks`](ikarita-git/hooks.md) · The calls for the hooks and their setup (11a, 11b): the paths in the git folder, the git setting, and the revisions. · uses 0, used by 0

### Row 2

- [module `ikarita-git::ignore`](ikarita-git/ignore.md) · Which paths git ignores (`git check-ignore`), for the warning `map-folder-ignored` (10d), and the rule that decides. · uses 0, used by 0
- [module `ikarita-git::ignored_files`](ikarita-git/ignored_files.md) · Asks git for the files that it ignores and whose names a list of patterns gives, for the note of map and open about routes and tables. · uses 2, used by 0
- [module `ikarita-git::reasons`](ikarita-git/reasons.md) · Reads the commits between two points from git, with the words that their authors wrote and the files of each one, so that the view Change can say why the code changed. · uses 0, used by 0
- [module `ikarita-git::renames`](ikarita-git/renames.md) · The renames between `HEAD` and the index or the working folder (29a, "Moves and removals"): the entry of a description file follows its part. · uses 2, used by 0
- [module `ikarita-git::replace`](ikarita-git/replace.md) · The replacement of `HEAD` with a tree (11e; D120, D160): the same parents, the same message byte for byte, the same author and committer, and a signature again with the same key when the commit had one. · uses 2, used by 0
- [module `ikarita-git::version`](ikarita-git/version.md) · The version of git (10a): the first three numbers after `git version `, and the oldest version that the tool needs. · uses 0, used by 0

### Row 3

- [module `ikarita-git::working`](ikarita-git/working.md) · Gives the blob of a file of the working folder, so that the change sees a changed picture and reads no picture that is the same. · uses 3, used by 0

### Row 4

- [module `ikarita-git::changes`](ikarita-git/changes.md) · The calls of the rule of the descriptions (10b, 11a, D341): the commit of a base, the paths that a change touches, and the hunks of one file. · uses 1, used by 2

### Row 5

- [module `ikarita-git::history`](ikarita-git/history.md) · The calls of the git history for the change view (13a, 13b): the changes that are not committed, the looks that are ancestors of `HEAD` (`ancestry`), a shallow clone, the author time of a commit, the hunks of a file against `HEAD`, the last change of the lines of a description, the counts of the commits after it, and the reads of the links to the code (`links`). · uses 4, used by 4
- [module `ikarita-git::unwritten`](ikarita-git/unwritten.md) · Decides which files of a commit the export leaves empty, and gives their content from git when something asks for it. · uses 2, used by 4

### Row 6

- [module `ikarita-git::export`](ikarita-git/export.md) · The export of a tree (13a, "The export"): the regular files of a commit, or of an index, written to a new temporary folder outside the repository, with each filter of the git configuration turned off, so that no program of the user runs and no network is used (D59). · uses 4, used by 2
- [module `ikarita-git::gitlinks`](ikarita-git/gitlinks.md) · The gitlinks of the index (`git ls-files --stage`), for the safety rule of the map folder (09a, step 1): a submodule at a path in any letter case, also one that is not checked out, whose folder is empty. · uses 1, used by 1
- [module `ikarita-git::index`](ikarita-git/~69ndex.md) · The calls on an index (11a, 11d): the fast path of the hook, the tree of an index, the paths that the tool adds, the unmerged paths, and the repair of the index after `git commit <paths>`. · uses 2, used by 2
- [module `ikarita-git::programs`](ikarita-git/programs.md) · The programs that a repository can name for git (13a, "No program of the repository"; D1078). · uses 0, used by 10
- [module `ikarita-git::reading`](ikarita-git/reading.md) · Compares the working folder with a commit and leaves the git index of the person as it is. · uses 2, used by 2
- [module `ikarita-git::temp`](ikarita-git/temp.md) · The temporary folders of the tool (13a, "The export", "The cleanup"): `<name>-<16 random hexadecimal digits>` with mode 700 in the temporary folder of the system, never inside the repository. · uses 0, used by 7
