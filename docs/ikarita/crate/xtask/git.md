---
type: Part
title: "module xtask::git"
description: "The environment of each git call of the tasks."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `xtask`](../xtask.md) › module `xtask::git`

# module `xtask::git`

- Kind: module
- Code: [`xtask/src/git.rs`](../../../../xtask/src/git.rs)

## What it does

> The environment of each git call of the tasks.
>
> A git hook sets variables such as `GIT_DIR`, `GIT_INDEX_FILE` and
> `GIT_WORK_TREE`. A task that runs inside a hook must not give them to
> its own git calls, or git would work on another repository. So each git
> call starts with the environment without each variable whose name
> starts with `GIT_`, and then sets only the variables that its caller
> gives.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `xtask::ci`](ci.md) · approximate · `use` line, path in the code · [`xtask/src/ci.rs:20`](../../../../xtask/src/ci.rs#L20)
- [module `xtask::files`](files.md) · approximate · `use` line · [`xtask/src/files.rs:13`](../../../../xtask/src/files.rs#L13)
- [module `xtask::lines`](lines.md) · approximate · `use` line · [`xtask/src/lines.rs:16`](../../../../xtask/src/lines.rs#L16)
- [module `xtask::mark`](mark.md) · approximate · `use` line · [`xtask/src/mark.rs:14`](../../../../xtask/src/mark.rs#L14)
- [module `xtask::name`](name.md) · approximate · `use` line · [`xtask/src/name.rs:21`](../../../../xtask/src/name.rs#L21)
- [module `xtask::readme`](readme.md) · approximate · `use` line · [`xtask/src/readme.rs:17`](../../../../xtask/src/readme.rs#L17)
- [module `xtask::view`](view.md) · approximate · 1 relation of a part inside · [`xtask/src/view/kept.rs:18`](../../../../xtask/src/view/kept.rs#L18)

Indirect: 1 more part, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
