---
type: Part
title: "module ikarita-exec::strip"
description: "The removal of the root of the tree from a text (03a, 03e): each occurrence of the root followed by `/`, and of the root after its symbolic links are resolved; and the same roots without their first `/` at the start of a path, as `cargo` prints a path from its folder `/` (` --> tmp/x/Cargo.toml:1:9`)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-exec`](../ikarita-exec.md) › module `ikarita-exec::strip`

# module `ikarita-exec::strip`

- Kind: module
- Code: [`crates/exec/src/strip.rs`](../../../../crates/exec/src/strip.rs)

## What it does

> The removal of the root of the tree from a text (03a, 03e): each
> occurrence of the root followed by `/`, and of the root after its
> symbolic links are resolved; and the same roots without their first
> `/` at the start of a path, as `cargo` prints a path from its folder
> `/` (` --> tmp/x/Cargo.toml:1:9`).

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `ikarita-exec::language`](language.md) · approximate · `use` line, path in the code · [`crates/exec/src/language.rs:18`](../../../../crates/exec/src/language.rs#L18)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_exec__language["module language"]
  crate__ikarita_exec__strip["module strip"]:::this
  crate__ikarita_exec__language -.-> crate__ikarita_exec__strip
  classDef this stroke-width:3px
```
