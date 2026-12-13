---
type: Part
title: "module xtask::name"
description: "The task `name`: the name of the product is in one place (16a, D148)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `xtask`](../xtask.md) › module `xtask::name`

# module `xtask::name`

- Kind: module
- Code: [`xtask/src/name.rs`](../../../../xtask/src/name.rs)

## What it does

> The task `name`: the name of the product is in one place (16a, D148).
>
> It fails when the name, in any case, is in a file of the code outside
> `crates/model/src/name.rs`. It scans the files that `lines` counts,
> except the files that 16a leaves out of this task. In a `Cargo.toml` the
> names of crates and the values of `repository` and `homepage` pass; in a
> Rust file a crate path (`<name>_model::NAME`) and a crate name after
> `use` or `extern crate` pass, but never inside a string literal.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`xtask/src/name.rs:17`](../../../../xtask/src/name.rs#L17)
- [module `xtask::error`](error.md) · approximate · `use` line · [`xtask/src/name.rs:19`](../../../../xtask/src/name.rs#L19)
- [module `xtask::files`](files.md) · approximate · `use` line, path in the code · [`xtask/src/name.rs:20`](../../../../xtask/src/name.rs#L20)
- [module `xtask::git`](git.md) · approximate · `use` line · [`xtask/src/name.rs:21`](../../../../xtask/src/name.rs#L21)

## Used by

- [module `xtask::ci`](ci.md) · approximate · `use` line · [`xtask/src/ci.rs:17`](../../../../xtask/src/ci.rs#L17)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__xtask__ci["module ci"]
  crate__xtask__error["module error"]
  crate__xtask__files["module files"]
  crate__xtask__git["module git"]
  crate__xtask__name["module name"]:::this
  crate__xtask__ci -.-> crate__xtask__name
  crate__xtask__name -.-> crate__ikarita_model
  crate__xtask__name -.-> crate__xtask__error
  crate__xtask__name -.-> crate__xtask__files
  crate__xtask__name -.-> crate__xtask__git
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This level has 2 parts inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph crate__xtask__name ["module name"]
    crate__xtask__name__manifest["module manifest"]
    crate__xtask__name__rust["module rust"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `xtask::name::manifest`](name/manifest.md) · The parts of a `Cargo.toml` where the name can be (16a): the names of crates (the key `name` of a target, the key or the `package` of a dependency, the crate of `[profile.<name>.package.<crate>]`) and the values of `repository` and `homepage`. · uses 0, used by 0
- [module `xtask::name::rust`](name/rust.md) · The parts of a Rust file where the name can be (16a): a path of a crate of the workspace (`<name>_model::NAME`), or a crate name after `use` or `extern crate` (`use <name>_model;`, `use <name>_core as core;`). · uses 0, used by 0
