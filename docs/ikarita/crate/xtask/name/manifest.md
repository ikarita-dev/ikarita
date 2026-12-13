---
type: Part
title: "module xtask::name::manifest"
description: "The parts of a `Cargo.toml` where the name can be (16a): the names of crates (the key `name` of a target, the key or the `package` of a dependency, the crate of `[profile.<name>.package.<crate>]`) and the values of `repository` and `homepage`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `xtask`](../../xtask.md) › [module `xtask::name`](../name.md) › module `xtask::name::manifest`

# module `xtask::name::manifest`

- Kind: module
- Code: [`xtask/src/name/manifest.rs`](../../../../../xtask/src/name/manifest.rs)

## What it does

> The parts of a `Cargo.toml` where the name can be (16a): the names of
> crates (the key `name` of a target, the key or the `package` of a
> dependency, the crate of `[profile.<name>.package.<crate>]`) and the
> values of `repository` and `homepage`.
>
> A `Cargo.toml` of the workspace writes each key on its own line, so the
> task reads it line by line and remembers the table of each line. An
> allowed value ends at its closing quote: a comment after it is scanned.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

None at this level.

## Neighbours

None at this level.
