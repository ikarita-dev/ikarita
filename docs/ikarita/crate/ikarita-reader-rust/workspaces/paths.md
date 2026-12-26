---
type: Part
title: "module ikarita-reader-rust::workspaces::paths"
description: "Turns a path that a Cargo.toml writes into a path of the repository, through symbolic links and the spelling of macOS."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::workspaces`](../workspaces.md) › module `ikarita-reader-rust::workspaces::paths`

# module `ikarita-reader-rust::workspaces::paths`

- Kind: module
- Code: [`crates/reader-rust/src/workspaces/paths.rs`](../../../../../crates/reader-rust/src/workspaces/paths.rs)

## What it does

The description file:

> Turns a path that a Cargo.toml writes into a path of the repository, through symbolic links and the spelling of macOS.

Written by claude-code/claude-opus-5-6 on 2026-12-26, for commit 6165454.

The doc comment:

> The paths of the tree: a path that a `Cargo.toml` writes becomes
> relative to the root, after the symbolic links of both are resolved
> (04a).

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-rust::workspaces::members`](members.md) · approximate · `use` line · [`crates/reader-rust/src/workspaces/members.rs:13`](../../../../../crates/reader-rust/src/workspaces/members.rs#L13)
- [module `ikarita-reader-rust::workspaces::package`](package.md) · approximate · `use` line · [`crates/reader-rust/src/workspaces/package.rs:11`](../../../../../crates/reader-rust/src/workspaces/package.rs#L11)
- [module `ikarita-reader-rust::workspaces::targets`](targets.md) · approximate · `use` line · [`crates/reader-rust/src/workspaces/targets.rs:10`](../../../../../crates/reader-rust/src/workspaces/targets.rs#L10)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__workspaces__members["module members"]
  crate__ikarita_reader_rust__workspaces__package["module package"]
  crate__ikarita_reader_rust__workspaces__paths["module paths"]:::this
  crate__ikarita_reader_rust__workspaces__targets["module targets"]
  crate__ikarita_reader_rust__workspaces__members -.-> crate__ikarita_reader_rust__workspaces__paths
  crate__ikarita_reader_rust__workspaces__package -.-> crate__ikarita_reader_rust__workspaces__paths
  crate__ikarita_reader_rust__workspaces__targets -.-> crate__ikarita_reader_rust__workspaces__paths
  classDef this stroke-width:3px
```
