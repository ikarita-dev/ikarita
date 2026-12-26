---
type: Part
title: "module ikarita-reader-rust::workspaces::glob"
description: "Tells which folders a pattern of the workspace members names, for example crates/*."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::workspaces`](../workspaces.md) › module `ikarita-reader-rust::workspaces::glob`

# module `ikarita-reader-rust::workspaces::glob`

- Kind: module
- Code: [`crates/reader-rust/src/workspaces/glob.rs`](../../../../../crates/reader-rust/src/workspaces/glob.rs)

## What it does

The description file:

> Tells which folders a pattern of the workspace members names, for example crates/*.

Written by claude-code/claude-opus-5-6 on 2026-12-26, for commit 6165454.

The doc comment:

> The patterns of `members` in a `[workspace]` (04a): `*`, `?`, `[…]` and
> `**`, name by name of a path.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-rust::workspaces::members`](members.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/workspaces/members.rs:9`](../../../../../crates/reader-rust/src/workspaces/members.rs#L9)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__workspaces__glob["module glob"]:::this
  crate__ikarita_reader_rust__workspaces__members["module members"]
  crate__ikarita_reader_rust__workspaces__members -.-> crate__ikarita_reader_rust__workspaces__glob
  classDef this stroke-width:3px
```
