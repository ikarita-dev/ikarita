---
type: Part
title: "module ikarita-reader-rust::workspaces::manifests"
description: "Reads each Cargo.toml one time, and says why one cannot be read: broken, a template, or no text."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::workspaces`](../workspaces.md) › module `ikarita-reader-rust::workspaces::manifests`

# module `ikarita-reader-rust::workspaces::manifests`

- Kind: module
- Code: [`crates/reader-rust/src/workspaces/manifests.rs`](../../../../../crates/reader-rust/src/workspaces/manifests.rs)

## What it does

The description file:

> Reads each Cargo.toml one time, and says why one cannot be read: broken, a template, or no text.

Written by claude-code/claude-opus-5-6 on 2026-12-26, for commit 6165454.

The doc comment:

> The `Cargo.toml` files of the tree, each one parsed one time (04a, "The
> manifests"): the reader reads them itself, and never runs `cargo`.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-rust::manifest`](../manifest.md) · approximate · `use` line · [`crates/reader-rust/src/workspaces/manifests.rs:11`](../../../../../crates/reader-rust/src/workspaces/manifests.rs#L11)

## Used by

- [module `ikarita-reader-rust::workspaces::members`](members.md) · approximate · `use` line · [`crates/reader-rust/src/workspaces/members.rs:11`](../../../../../crates/reader-rust/src/workspaces/members.rs#L11)
- [module `ikarita-reader-rust::workspaces::package`](package.md) · approximate · `use` line · [`crates/reader-rust/src/workspaces/package.rs:10`](../../../../../crates/reader-rust/src/workspaces/package.rs#L10)
- [module `ikarita-reader-rust::workspaces::targets`](targets.md) · approximate · `use` line · [`crates/reader-rust/src/workspaces/targets.rs:9`](../../../../../crates/reader-rust/src/workspaces/targets.rs#L9)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__manifest["module manifest"]:::outside
  crate__ikarita_reader_rust__workspaces__manifests["module manifests"]:::this
  crate__ikarita_reader_rust__workspaces__members["module members"]
  crate__ikarita_reader_rust__workspaces__package["module package"]
  crate__ikarita_reader_rust__workspaces__targets["module targets"]
  crate__ikarita_reader_rust__workspaces__manifests -.-> crate__ikarita_reader_rust__manifest
  crate__ikarita_reader_rust__workspaces__members -.-> crate__ikarita_reader_rust__workspaces__manifests
  crate__ikarita_reader_rust__workspaces__package -.-> crate__ikarita_reader_rust__workspaces__manifests
  crate__ikarita_reader_rust__workspaces__targets -.-> crate__ikarita_reader_rust__workspaces__manifests
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
