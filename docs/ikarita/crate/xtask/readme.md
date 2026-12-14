---
type: Part
title: "module xtask::readme"
description: "The task `readme` (16a, D159): `crates-io.md`, the page of the crate on crates.io, is `README.md` without its front matter."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `xtask`](../xtask.md) › module `xtask::readme`

# module `xtask::readme`

- Kind: module
- Code: [`xtask/src/readme.rs`](../../../../xtask/src/readme.rs)

## What it does

> The task `readme` (16a, D159): `crates-io.md`, the page of the crate
> on crates.io, is `README.md` without its front matter. The renderer of
> crates.io shows a front matter as a large heading, so the package uses
> this second file.
>
> The rule: `README.md` starts with the line `---`; the front matter ends
> at the next line that is exactly `---`. The page is the bytes after that
> line, with one blank line after it removed when it is there.

## Entry points and pages

None.

## Uses

- [module `xtask::error`](error.md) · approximate · `use` line, path in the code · [`xtask/src/readme.rs:16`](../../../../xtask/src/readme.rs#L16)
- [module `xtask::git`](git.md) · approximate · `use` line · [`xtask/src/readme.rs:17`](../../../../xtask/src/readme.rs#L17)

## Used by

- [module `xtask::ci`](ci.md) · approximate · `use` line · [`xtask/src/ci.rs:17`](../../../../xtask/src/ci.rs#L17)

## Neighbours

```mermaid
flowchart TB
  crate__xtask__ci["module ci"]
  crate__xtask__error["module error"]
  crate__xtask__git["module git"]
  crate__xtask__readme["module readme"]:::this
  crate__xtask__ci -.-> crate__xtask__readme
  crate__xtask__readme -.-> crate__xtask__error
  crate__xtask__readme -.-> crate__xtask__git
  classDef this stroke-width:3px
```
