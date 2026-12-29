---
type: Part
title: "module ikarita-git::history"
description: "The calls of the git history for the change view (13a, 13b): the changes that are not committed, the looks that are ancestors of `HEAD` (`ancestry`), a shallow clone, the author time of a commit, the hunks of a file against `HEAD`, the last change of the lines of a description, the counts of the commits after it, and the reads of the links to the code (`links`)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-git`](../ikarita-git.md) › module `ikarita-git::history`

# module `ikarita-git::history`

- Kind: module
- Code: [`crates/git/src/history.rs`](../../../../crates/git/src/history.rs)

## What it does

> The calls of the git history for the change view (13a, 13b): the
> changes that are not committed, the looks that are ancestors of
> `HEAD` (`ancestry`), a shallow clone, the author time of a commit, the
> hunks of a file against `HEAD`, the last change of the lines of a
> description, the counts of the commits after it, and the reads of the
> links to the code (`links`).
>
> Each call runs in `top`, the root of the worktree (13a). Each path
> that the tool gives is a literal path from that root, never an option
> and never pathspec magic: each call that takes a path sets the
> pathspec variables of git (`LITERAL` below), so
> that a variable of the person (`GIT_GLOB_PATHSPECS`,
> `GIT_ICASE_PATHSPECS`) never makes a path match another file, and each
> path comes after `--` or inside `-L <first>,<last>:<path>`.
>
> The output that the tool reads never depends on the setting of the
> person: each call names the options that its output needs
> (`--no-show-signature` and `--no-color` for `log`; `--no-renames` or
> `-M`, `--inter-hunk-context=0` and `--no-relative` for `diff`;
> `--renames` for `status`), so that `log.showSignature`, `color.ui`,
> `diff.renames`, `diff.interHunkContext`, `diff.relative` and
> `status.renames` change nothing. `%H` and `%at` are never decorated
> or abbreviated, and the `-z` output of `status` is never quoted.

## Entry points and pages

None.

## Uses

- [module `ikarita-git::changes`](changes.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/git/src/history.rs:28`](../../../../crates/git/src/history.rs#L28)
- [module `ikarita-git::programs`](programs.md) · approximate · `use` line, path in the code · [`crates/git/src/history.rs:29`](../../../../crates/git/src/history.rs#L29)
- [module `ikarita-git::reading`](reading.md) · approximate · `use` line · [`crates/git/src/history.rs:30`](../../../../crates/git/src/history.rs#L30)
- [module `ikarita-git::unwritten`](unwritten.md) · approximate · 1 relation of a part inside · [`crates/git/src/history/pass.rs:16`](../../../../crates/git/src/history/pass.rs#L16)

Indirect: 3 more parts, through the parts above.

## Used by

- [module `ikarita-git::changes`](changes.md) · approximate · `use` line · [`crates/git/src/changes.rs:13`](../../../../crates/git/src/changes.rs#L13)
- [module `ikarita-git::commit`](commit.md) · approximate · `use` line · [`crates/git/src/commit.rs:6`](../../../../crates/git/src/commit.rs#L6)
- [module `ikarita-git::gitlinks`](gitlinks.md) · approximate · `use` line · [`crates/git/src/gitlinks.rs:7`](../../../../crates/git/src/gitlinks.rs#L7)
- [module `ikarita-git::ignored_files`](ignored_files.md) · approximate · `use` line · [`crates/git/src/ignored_files.rs:6`](../../../../crates/git/src/ignored_files.rs#L6)

Indirect: 5 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_git__changes["module changes"]
  crate__ikarita_git__commit["module commit"]
  crate__ikarita_git__gitlinks["module gitlinks"]
  crate__ikarita_git__history["module history"]:::this
  crate__ikarita_git__ignored_Ufiles["module ignored_files"]
  crate__ikarita_git__programs["module programs"]
  crate__ikarita_git__reading["module reading"]
  crate__ikarita_git__unwritten["module unwritten"]
  crate__ikarita_git__changes -.-> crate__ikarita_git__history
  crate__ikarita_git__commit -.-> crate__ikarita_git__history
  crate__ikarita_git__gitlinks -.-> crate__ikarita_git__history
  crate__ikarita_git__history -.-> crate__ikarita_git__changes
  crate__ikarita_git__history -.-> crate__ikarita_git__programs
  crate__ikarita_git__history -.-> crate__ikarita_git__reading
  crate__ikarita_git__history -.-> crate__ikarita_git__unwritten
  crate__ikarita_git__ignored_Ufiles -.-> crate__ikarita_git__history
  classDef this stroke-width:3px
```

## Inside

This part has 4 parts inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  crate__ikarita_git__changes["module changes"]:::outside
  crate__ikarita_git__unwritten["module unwritten"]:::outside
  subgraph crate__ikarita_git__history ["module history"]
    crate__ikarita_git__history__ancestry["module ancestry"]
    crate__ikarita_git__history__first_Uparent["module first_parent"]
    crate__ikarita_git__history__links["module links"]
    crate__ikarita_git__history__pass["module pass"]
  end
  crate__ikarita_git__history__pass -.-> crate__ikarita_git__changes
  crate__ikarita_git__history__pass -.-> crate__ikarita_git__unwritten
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-git::history::ancestry`](history/ancestry.md) · The commits of a list that are ancestors of a commit (13a, "The default rule"), with at most three git calls whatever the length of the list (audit of M3, finding 5): · uses 0, used by 0
- [module `ikarita-git::history::first_parent`](history/first_parent.md) · Lists the files that changed since an older commit, so that the ages of the other descriptions are used again after a commit. · uses 0, used by 0
- [module `ikarita-git::history::links`](history/links.md) · The calls for the links to the code (12e, "A place in the code"): the address of the remote `origin`, and whether a branch of `origin` contains a commit. · uses 0, used by 0
- [module `ikarita-git::history::pass`](history/pass.md) · One pass over the history (13b, "One pass for many ages"): the commits before `HEAD`, the files that each one changes against each parent, the hunks of some of these changes, and the number of lines of a file. · uses 2, used by 0
