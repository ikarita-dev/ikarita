---
type: Part
title: "module ikarita-git::history::links"
description: "The calls for the links to the code (12e, \"A place in the code\") and for the date of `HEAD` (14a, `commit.date`): the committer time of a commit, the address of the remote `origin`, and whether a branch of `origin` contains a commit."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-git`](../../ikarita-git.md) › [module `ikarita-git::history`](../history.md) › module `ikarita-git::history::links`

# module `ikarita-git::history::links`

- Kind: module
- Code: [`crates/git/src/history/links.rs`](../../../../../crates/git/src/history/links.rs)

## What it does

> The calls for the links to the code (12e, "A place in the code") and
> for the date of `HEAD` (14a, `commit.date`): the committer time of a
> commit, the address of the remote `origin`, and whether a branch of
> `origin` contains a commit. None of them uses the network.
>
> The output never depends on the setting of the person: `log` gets
> `--no-show-signature` and `--no-color`, and `%ct` is never decorated;
> `for-each-ref` gets its own `--format`. A commit is a full object name
> that the caller checked, and it comes after `--end-of-options` (or as
> the value of `--contains=`), so it is never read as an option.
>
> The address of `origin` is given only to the caller, which keeps two
> checked names of it at most (12e, step 2); an error of these calls
> holds the message of git, never the address.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

None at this level.

## Neighbours

None at this level.
