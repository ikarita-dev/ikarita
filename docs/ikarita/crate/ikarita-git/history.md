---
type: Part
title: "module ikarita-git::history"
description: "The calls of the git history for the change view (13a, 13b): the changes that are not committed, the ancestry of a look, a shallow clone, the author time of a commit, the hunks of a file against `HEAD`, the last change of the lines of a description, and the counts of the commits after it."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-git`](../ikarita-git.md) › module `ikarita-git::history`

# module `ikarita-git::history`

- Kind: module
- Code: [`crates/git/src/history.rs`](../../../../crates/git/src/history.rs)

## What it does

> The calls of the git history for the change view (13a, 13b): the
> changes that are not committed, the ancestry of a look, a shallow
> clone, the author time of a commit, the hunks of a file against `HEAD`,
> the last change of the lines of a description, and the counts of the
> commits after it.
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

None at this level.

## Used by

None at this level.

## Neighbours

None at this level.
