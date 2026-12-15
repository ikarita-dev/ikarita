---
type: Part
title: "module ikarita-git::history::ancestry"
description: "The commits of a list that are ancestors of a commit (13a, \"The default rule\"), with at most three git calls whatever the length of the list (audit of M3, finding 5):"
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-git`](../../ikarita-git.md) › [module `ikarita-git::history`](../history.md) › module `ikarita-git::history::ancestry`

# module `ikarita-git::history::ancestry`

- Kind: module
- Code: [`crates/git/src/history/ancestry.rs`](../../../../../crates/git/src/history/ancestry.rs)

## What it does

> The commits of a list that are ancestors of a commit (13a, "The
> default rule"), with at most three git calls whatever the length of
> the list (audit of M3, finding 5):
>
> 1. `git rev-list --no-walk --ignore-missing <commit>…`: the commits of
>    the list that are in the repository. A commit that is gone, or a
>    name that is not a commit, is not printed as itself.
> 2. `git merge-base --octopus --all <of> <commit>…`: the bases, each a
>    common ancestor of `<of>` and of each commit (exit 1: none).
> 3. `git rev-list <of> --not <base>…`: the ancestors of `<of>` that are
>    not ancestors of a base.
>
> A commit of the list is an ancestor of `<of>` exactly when step 3
> prints it or it is a base: an ancestor of a base is also a descendant
> of that base (a base is a common ancestor), so it is the base itself.
> A walk that git ends late (dates out of order) prints only more
> ancestors of `<of>`, never a commit that is not one.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

None at this level.

## Neighbours

None at this level.
