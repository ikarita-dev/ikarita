---
type: Part
title: "module xtask::exceptions"
description: "The exceptions file of the line rule, `xtask/line-exceptions.toml` (16a, D119)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `xtask`](../xtask.md) › module `xtask::exceptions`

# module `xtask::exceptions`

- Kind: module
- Code: [`xtask/src/exceptions.rs`](../../../../xtask/src/exceptions.rs)

## What it does

> The exceptions file of the line rule, `xtask/line-exceptions.toml`
> (16a, D119).
>
> The file is a small part of TOML: blank lines, comment lines that start
> with `#`, and lines `"<path>" = "<one sentence of reason>"`. The task
> reads it with its own code, so it needs no library. Each other line is
> an error.

## Entry points and pages

None.

## Uses

- [module `xtask::error`](error.md) · approximate · `use` line, path in the code · [`xtask/src/exceptions.rs:14`](../../../../xtask/src/exceptions.rs#L14)

## Used by

- [module `xtask::lines`](lines.md) · approximate · `use` line, path in the code · [`xtask/src/lines.rs:14`](../../../../xtask/src/lines.rs#L14)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__xtask__error["module error"]
  crate__xtask__exceptions["module exceptions"]:::this
  crate__xtask__lines["module lines"]
  crate__xtask__exceptions -.-> crate__xtask__error
  crate__xtask__lines -.-> crate__xtask__exceptions
  classDef this stroke-width:3px
```
