---
type: Part
title: "module xtask::lines"
description: "The task `lines`: the size of a file of the code (16a, D119)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `xtask`](../xtask.md) › module `xtask::lines`

# module `xtask::lines`

- Kind: module
- Code: [`xtask/src/lines.rs`](../../../../xtask/src/lines.rs)

## What it does

> The task `lines`: the size of a file of the code (16a, D119).
>
> It fails for a file over 350 lines that is not in the exceptions file,
> for each file over 600 lines, and for a listed file that has 350 lines
> or less. It also fails for a listed path that is not a file of the code,
> so that the list never holds an old entry.

## Entry points and pages

None.

## Uses

- [module `xtask::error`](error.md) · approximate · `use` line · [`xtask/src/lines.rs:13`](../../../../xtask/src/lines.rs#L13)
- [module `xtask::exceptions`](exceptions.md) · approximate · `use` line, path in the code · [`xtask/src/lines.rs:14`](../../../../xtask/src/lines.rs#L14)
- [module `xtask::files`](files.md) · approximate · `use` line, path in the code · [`xtask/src/lines.rs:15`](../../../../xtask/src/lines.rs#L15)
- [module `xtask::git`](git.md) · approximate · `use` line · [`xtask/src/lines.rs:16`](../../../../xtask/src/lines.rs#L16)

## Used by

- [module `xtask::ci`](ci.md) · approximate · `use` line · [`xtask/src/ci.rs:18`](../../../../xtask/src/ci.rs#L18)

## Neighbours

```mermaid
flowchart TB
  crate__xtask__ci["module ci"]
  crate__xtask__error["module error"]
  crate__xtask__exceptions["module exceptions"]
  crate__xtask__files["module files"]
  crate__xtask__git["module git"]
  crate__xtask__lines["module lines"]:::this
  crate__xtask__ci -.-> crate__xtask__lines
  crate__xtask__lines -.-> crate__xtask__error
  crate__xtask__lines -.-> crate__xtask__exceptions
  crate__xtask__lines -.-> crate__xtask__files
  crate__xtask__lines -.-> crate__xtask__git
  classDef this stroke-width:3px
```
