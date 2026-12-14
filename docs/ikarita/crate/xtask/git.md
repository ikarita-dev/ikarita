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

None at this level.

## Used by

- [module `xtask::ci`](ci.md) · approximate · `use` line, path in the code · [`xtask/src/ci.rs:16`](../../../../xtask/src/ci.rs#L16)
- [module `xtask::files`](files.md) · approximate · `use` line · [`xtask/src/files.rs:13`](../../../../xtask/src/files.rs#L13)
- [module `xtask::lines`](lines.md) · approximate · `use` line · [`xtask/src/lines.rs:16`](../../../../xtask/src/lines.rs#L16)
- [module `xtask::name`](name.md) · approximate · `use` line · [`xtask/src/name.rs:21`](../../../../xtask/src/name.rs#L21)
- [module `xtask::readme`](readme.md) · approximate · `use` line · [`xtask/src/readme.rs:17`](../../../../xtask/src/readme.rs#L17)

## Neighbours

```mermaid
flowchart TB
  crate__xtask__ci["module ci"]
  crate__xtask__files["module files"]
  crate__xtask__git["module git"]:::this
  crate__xtask__lines["module lines"]
  crate__xtask__name["module name"]
  crate__xtask__readme["module readme"]
  crate__xtask__ci -.-> crate__xtask__git
  crate__xtask__files -.-> crate__xtask__git
  crate__xtask__lines -.-> crate__xtask__git
  crate__xtask__name -.-> crate__xtask__git
  crate__xtask__readme -.-> crate__xtask__git
  classDef this stroke-width:3px
```
