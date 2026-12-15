---
type: Part
title: "module xtask::files"
description: "The files of the code: each regular file that git tracks with an extension of the code, except the files that 16a leaves out."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `xtask`](../xtask.md) › module `xtask::files`

# module `xtask::files`

- Kind: module
- Code: [`xtask/src/files.rs`](../../../../xtask/src/files.rs)

## What it does

> The files of the code: each regular file that git tracks with an
> extension of the code, except the files that 16a leaves out. `lines`
> counts them and `name` scans them.

## Entry points and pages

None.

## Uses

- [module `xtask::error`](error.md) · approximate · `use` line, path in the code · [`xtask/src/files.rs:12`](../../../../xtask/src/files.rs#L12)
- [module `xtask::git`](git.md) · approximate · `use` line · [`xtask/src/files.rs:13`](../../../../xtask/src/files.rs#L13)

## Used by

- [module `xtask::lines`](lines.md) · approximate · `use` line, path in the code · [`xtask/src/lines.rs:15`](../../../../xtask/src/lines.rs#L15)
- [module `xtask::mark`](mark.md) · approximate · `use` line, path in the code · [`xtask/src/mark.rs:13`](../../../../xtask/src/mark.rs#L13)
- [module `xtask::name`](name.md) · approximate · `use` line, path in the code · [`xtask/src/name.rs:20`](../../../../xtask/src/name.rs#L20)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__xtask__error["module error"]
  crate__xtask__files["module files"]:::this
  crate__xtask__git["module git"]
  crate__xtask__lines["module lines"]
  crate__xtask__mark["module mark"]
  crate__xtask__name["module name"]
  crate__xtask__files -.-> crate__xtask__error
  crate__xtask__files -.-> crate__xtask__git
  crate__xtask__lines -.-> crate__xtask__files
  crate__xtask__mark -.-> crate__xtask__files
  crate__xtask__name -.-> crate__xtask__files
  classDef this stroke-width:3px
```
