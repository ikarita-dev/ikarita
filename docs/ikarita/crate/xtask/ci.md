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
> the first step that fails. On a Mac it also runs clippy for Linux. It also
> checks the program with the oldest Rust, as the job `msrv`, and the folders
> of the views, as the job `view`.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, and 1 relation of a part inside · [`xtask/src/ci.rs:17`](../../../../xtask/src/ci.rs#L17)
- [module `xtask::error`](error.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`xtask/src/ci.rs:19`](../../../../xtask/src/ci.rs#L19)
- [module `xtask::git`](git.md) · approximate · `use` line, path in the code · [`xtask/src/ci.rs:20`](../../../../xtask/src/ci.rs#L20)
- [module `xtask::lines`](lines.md) · approximate · `use` line · [`xtask/src/ci.rs:21`](../../../../xtask/src/ci.rs#L21)
- [module `xtask::mark`](mark.md) · approximate · `use` line · [`xtask/src/ci.rs:21`](../../../../xtask/src/ci.rs#L21)
- [module `xtask::name`](name.md) · approximate · `use` line · [`xtask/src/ci.rs:21`](../../../../xtask/src/ci.rs#L21)
- [module `xtask::readme`](readme.md) · approximate · `use` line · [`xtask/src/ci.rs:21`](../../../../xtask/src/ci.rs#L21)
- [module `xtask::view`](view.md) · approximate · `use` line · [`xtask/src/ci.rs:21`](../../../../xtask/src/ci.rs#L21)

Indirect: 5 more parts, through the parts above.

## Used by

None.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 2 parts inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__xtask__error["module error"]:::outside
  subgraph crate__xtask__ci ["module ci"]
    crate__xtask__ci__linux["module linux"]
    crate__xtask__ci__oldest["module oldest"]
  end
  crate__xtask__ci__oldest -.-> crate__ikarita_model
  crate__xtask__ci__oldest -.-> crate__xtask__error
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `xtask::ci::linux`](ci/linux.md) · Clippy for Linux on a Mac (16b): the job `lint` runs on Linux, and code that only a test for macOS uses is dead code there. · uses 0, used by 0
- [module `xtask::ci::oldest`](ci/oldest.md) · The build with the oldest Rust (16a): the job `msrv` builds the published program with the `rust-version` of the workspace. · uses 2, used by 0
