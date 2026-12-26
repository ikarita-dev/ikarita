---
type: Part
title: "module ikarita-reader-rust::workspaces::require"
description: "Writes the version of a dependency in the one form of cargo, so that 1.2 and ^1.2 look the same on the map."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::workspaces`](../workspaces.md) › module `ikarita-reader-rust::workspaces::require`

# module `ikarita-reader-rust::workspaces::require`

- Kind: module
- Code: [`crates/reader-rust/src/workspaces/require.rs`](../../../../../crates/reader-rust/src/workspaces/require.rs)

## What it does

The description file:

> Writes the version of a dependency in the one form of cargo, so that 1.2 and ^1.2 look the same on the map.

Written by claude-code/claude-opus-5-6 on 2026-12-26, for commit 6165454.

The doc comment:

> The version of a dependency in the one form of `cargo` (04a): `1.2` is
> `^1.2`, and the parts have `, ` between them.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-rust::workspaces::package`](package.md) · approximate · `use` line · [`crates/reader-rust/src/workspaces/package.rs:12`](../../../../../crates/reader-rust/src/workspaces/package.rs#L12)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__workspaces__package["module package"]
  crate__ikarita_reader_rust__workspaces__require["module require"]:::this
  crate__ikarita_reader_rust__workspaces__package -.-> crate__ikarita_reader_rust__workspaces__require
  classDef this stroke-width:3px
```
