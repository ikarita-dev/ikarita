---
type: Part
title: "module xtask::mark"
description: "The task `mark`: git never tracks a file named `Cargo.toml.orig` (16a, D161)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `xtask`](../xtask.md) › module `xtask::mark`

# module `xtask::mark`

- Kind: module
- Code: [`xtask/src/mark.rs`](../../../../xtask/src/mark.rs)

## What it does

> The task `mark`: git never tracks a file named `Cargo.toml.orig` (16a,
> D161). Cargo writes that file only into a package, so the build
> script of the tool takes it as the mark of a build of the published
> package, a release build (11c, "The builds"). A tracked copy would make
> each build of a clone a release build.

## Entry points and pages

None.

## Uses

- [module `xtask::error`](error.md) · approximate · `use` line · [`xtask/src/mark.rs:12`](../../../../xtask/src/mark.rs#L12)
- [module `xtask::files`](files.md) · approximate · `use` line, path in the code · [`xtask/src/mark.rs:13`](../../../../xtask/src/mark.rs#L13)
- [module `xtask::git`](git.md) · approximate · `use` line · [`xtask/src/mark.rs:14`](../../../../xtask/src/mark.rs#L14)

## Used by

- [module `xtask::ci`](ci.md) · approximate · `use` line · [`xtask/src/ci.rs:17`](../../../../xtask/src/ci.rs#L17)

## Neighbours

```mermaid
flowchart TB
  crate__xtask__ci["module ci"]
  crate__xtask__error["module error"]
  crate__xtask__files["module files"]
  crate__xtask__git["module git"]
  crate__xtask__mark["module mark"]:::this
  crate__xtask__ci -.-> crate__xtask__mark
  crate__xtask__mark -.-> crate__xtask__error
  crate__xtask__mark -.-> crate__xtask__files
  crate__xtask__mark -.-> crate__xtask__git
  classDef this stroke-width:3px
```
