---
type: Part
title: "module ikarita-reader-rust::manifest"
description: "The place of the Cargo description of a crate (04b, \"Descriptions\"): the line of the key `description` in `[package]`, or in `[workspace.package]` of the root `Cargo.toml` when the crate takes it from its workspace."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-rust`](../ikarita-reader-rust.md) › module `ikarita-reader-rust::manifest`

# module `ikarita-reader-rust::manifest`

- Kind: module
- Code: [`crates/reader-rust/src/manifest.rs`](../../../../crates/reader-rust/src/manifest.rs)

## What it does

> The place of the Cargo description of a crate (04b, "Descriptions"):
> the line of the key `description` in `[package]`, or in
> `[workspace.package]` of the root `Cargo.toml` when the crate takes it
> from its workspace.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/manifest.rs:8`](../../../../crates/reader-rust/src/manifest.rs#L8)

## Used by

- [module `ikarita-reader-rust::parts`](parts.md) · approximate · `use` line · [`crates/reader-rust/src/parts.rs:14`](../../../../crates/reader-rust/src/parts.rs#L14)
- [module `ikarita-reader-rust::workspaces`](workspaces.md) · approximate · 1 relation of a part inside · [`crates/reader-rust/src/workspaces/manifests.rs:11`](../../../../crates/reader-rust/src/workspaces/manifests.rs#L11)

Indirect: 15 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__manifest["module manifest"]:::this
  crate__ikarita_reader_rust__parts["module parts"]
  crate__ikarita_reader_rust__workspaces["module workspaces"]
  crate__ikarita_reader_rust__manifest -.-> crate__ikarita_model
  crate__ikarita_reader_rust__parts -.-> crate__ikarita_reader_rust__manifest
  crate__ikarita_reader_rust__workspaces -.-> crate__ikarita_reader_rust__manifest
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
