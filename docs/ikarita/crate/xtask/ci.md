---
type: Part
title: "module xtask::ci"
description: "The task `ci`: runs on this computer the steps of the jobs `lint` and `test` of `.github/workflows/ci.yml` (16b), in their order, and stops at the first step that fails."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `xtask`](../xtask.md) › module `xtask::ci`

# module `xtask::ci`

- Kind: module
- Code: [`xtask/src/ci.rs`](../../../../xtask/src/ci.rs)

## What it does

> The task `ci`: runs on this computer the steps of the jobs `lint` and
> `test` of `.github/workflows/ci.yml` (16b), in their order, and stops at
> the first step that fails. On a Mac it also runs clippy for Linux.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`xtask/src/ci.rs:14`](../../../../xtask/src/ci.rs#L14)
- [module `xtask::error`](error.md) · approximate · `use` line, path in the code · [`xtask/src/ci.rs:16`](../../../../xtask/src/ci.rs#L16)
- [module `xtask::git`](git.md) · approximate · `use` line, path in the code · [`xtask/src/ci.rs:17`](../../../../xtask/src/ci.rs#L17)
- [module `xtask::lines`](lines.md) · approximate · `use` line · [`xtask/src/ci.rs:18`](../../../../xtask/src/ci.rs#L18)
- [module `xtask::mark`](mark.md) · approximate · `use` line · [`xtask/src/ci.rs:18`](../../../../xtask/src/ci.rs#L18)
- [module `xtask::name`](name.md) · approximate · `use` line · [`xtask/src/ci.rs:18`](../../../../xtask/src/ci.rs#L18)
- [module `xtask::readme`](readme.md) · approximate · `use` line · [`xtask/src/ci.rs:18`](../../../../xtask/src/ci.rs#L18)

Indirect: 2 more parts, through the parts above.

## Used by

None.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 1 part inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph crate__xtask__ci ["module ci"]
    crate__xtask__ci__linux["module linux"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `xtask::ci::linux`](ci/linux.md) · Clippy for Linux on a Mac (16b): the job `lint` runs on Linux, and code that only a test for macOS uses is dead code there. · uses 0, used by 0
