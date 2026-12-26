---
type: Part
title: "module ikarita-reader-rust::workspaces::targets"
description: "Finds the library, the programs and the other targets of a crate from its Cargo.toml and its files, with the rules of cargo."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::workspaces`](../workspaces.md) › module `ikarita-reader-rust::workspaces::targets`

# module `ikarita-reader-rust::workspaces::targets`

- Kind: module
- Code: [`crates/reader-rust/src/workspaces/targets.rs`](../../../../../crates/reader-rust/src/workspaces/targets.rs)

## What it does

The description file:

> Finds the library, the programs and the other targets of a crate from its Cargo.toml and its files, with the rules of cargo.

Written by claude-code/claude-opus-5-6 on 2026-12-26, for commit 6165454.

The doc comment:

> The targets of a package (04a, "The targets"): the library, the `bin`
> targets and the files of the others, from the `Cargo.toml` and from the
> files that are there, with the rules of `cargo`.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-rust::workspaces::manifests`](manifests.md) · approximate · `use` line · [`crates/reader-rust/src/workspaces/targets.rs:9`](../../../../../crates/reader-rust/src/workspaces/targets.rs#L9)
- [module `ikarita-reader-rust::workspaces::paths`](paths.md) · approximate · `use` line · [`crates/reader-rust/src/workspaces/targets.rs:10`](../../../../../crates/reader-rust/src/workspaces/targets.rs#L10)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-rust::workspaces::package`](package.md) · approximate · `use` line · [`crates/reader-rust/src/workspaces/package.rs:13`](../../../../../crates/reader-rust/src/workspaces/package.rs#L13)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__workspaces__manifests["module manifests"]
  crate__ikarita_reader_rust__workspaces__package["module package"]
  crate__ikarita_reader_rust__workspaces__paths["module paths"]
  crate__ikarita_reader_rust__workspaces__targets["module targets"]:::this
  crate__ikarita_reader_rust__workspaces__package -.-> crate__ikarita_reader_rust__workspaces__targets
  crate__ikarita_reader_rust__workspaces__targets -.-> crate__ikarita_reader_rust__workspaces__manifests
  crate__ikarita_reader_rust__workspaces__targets -.-> crate__ikarita_reader_rust__workspaces__paths
  classDef this stroke-width:3px
```
