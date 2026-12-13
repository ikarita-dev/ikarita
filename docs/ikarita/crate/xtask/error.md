---
type: Part
title: "module xtask::error"
description: "The errors of the tasks."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `xtask`](../xtask.md) › module `xtask::error`

# module `xtask::error`

- Kind: module
- Code: [`xtask/src/error.rs`](../../../../xtask/src/error.rs)

## What it does

> The errors of the tasks. A finding of a check is not an error: an error
> means that the task could not run.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `xtask::ci`](ci.md) · approximate · `use` line, path in the code · [`xtask/src/ci.rs:15`](../../../../xtask/src/ci.rs#L15)
- [module `xtask::exceptions`](exceptions.md) · approximate · `use` line, path in the code · [`xtask/src/exceptions.rs:14`](../../../../xtask/src/exceptions.rs#L14)
- [module `xtask::files`](files.md) · approximate · `use` line, path in the code · [`xtask/src/files.rs:12`](../../../../xtask/src/files.rs#L12)
- [module `xtask::lines`](lines.md) · approximate · `use` line · [`xtask/src/lines.rs:13`](../../../../xtask/src/lines.rs#L13)
- [module `xtask::name`](name.md) · approximate · `use` line · [`xtask/src/name.rs:19`](../../../../xtask/src/name.rs#L19)

## Neighbours

```mermaid
flowchart TB
  crate__xtask__ci["module ci"]
  crate__xtask__error["module error"]:::this
  crate__xtask__exceptions["module exceptions"]
  crate__xtask__files["module files"]
  crate__xtask__lines["module lines"]
  crate__xtask__name["module name"]
  crate__xtask__ci -.-> crate__xtask__error
  crate__xtask__exceptions -.-> crate__xtask__error
  crate__xtask__files -.-> crate__xtask__error
  crate__xtask__lines -.-> crate__xtask__error
  crate__xtask__name -.-> crate__xtask__error
  classDef this stroke-width:3px
```
