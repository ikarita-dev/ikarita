---
type: Part
title: "module ikarita-reader-rust::workspaces::package"
description: "Makes a package with its description and its dependencies, also the values that it takes from its workspace."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::workspaces`](../workspaces.md) › module `ikarita-reader-rust::workspaces::package`

# module `ikarita-reader-rust::workspaces::package`

- Kind: module
- Code: [`crates/reader-rust/src/workspaces/package.rs`](../../../../../crates/reader-rust/src/workspaces/package.rs)

## What it does

The description file:

> Makes a package with its description and its dependencies, also the values that it takes from its workspace.

Written by claude-code/claude-opus-5-6 on 2026-12-26, for commit 6165454.

The doc comment:

> A package from its `Cargo.toml` and the one of its workspace (04a, "The
> package"): the values that it takes from the workspace, and its
> dependencies.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/reader-rust/src/workspaces/package.rs:7`](../../../../../crates/reader-rust/src/workspaces/package.rs#L7)
- [module `ikarita-reader-rust::workspaces::manifests`](manifests.md) · approximate · `use` line · [`crates/reader-rust/src/workspaces/package.rs:10`](../../../../../crates/reader-rust/src/workspaces/package.rs#L10)
- [module `ikarita-reader-rust::workspaces::paths`](paths.md) · approximate · `use` line · [`crates/reader-rust/src/workspaces/package.rs:11`](../../../../../crates/reader-rust/src/workspaces/package.rs#L11)
- [module `ikarita-reader-rust::workspaces::require`](require.md) · approximate · `use` line · [`crates/reader-rust/src/workspaces/package.rs:12`](../../../../../crates/reader-rust/src/workspaces/package.rs#L12)
- [module `ikarita-reader-rust::workspaces::targets`](targets.md) · approximate · `use` line · [`crates/reader-rust/src/workspaces/package.rs:13`](../../../../../crates/reader-rust/src/workspaces/package.rs#L13)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-rust::workspaces::members`](members.md) · approximate · `use` line · [`crates/reader-rust/src/workspaces/members.rs:12`](../../../../../crates/reader-rust/src/workspaces/members.rs#L12)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__workspaces__manifests["module manifests"]
  crate__ikarita_reader_rust__workspaces__members["module members"]
  crate__ikarita_reader_rust__workspaces__package["module package"]:::this
  crate__ikarita_reader_rust__workspaces__paths["module paths"]
  crate__ikarita_reader_rust__workspaces__require["module require"]
  crate__ikarita_reader_rust__workspaces__targets["module targets"]
  crate__ikarita_reader_rust__workspaces__members -.-> crate__ikarita_reader_rust__workspaces__package
  crate__ikarita_reader_rust__workspaces__package -.-> crate__ikarita_model
  crate__ikarita_reader_rust__workspaces__package -.-> crate__ikarita_reader_rust__workspaces__manifests
  crate__ikarita_reader_rust__workspaces__package -.-> crate__ikarita_reader_rust__workspaces__paths
  crate__ikarita_reader_rust__workspaces__package -.-> crate__ikarita_reader_rust__workspaces__require
  crate__ikarita_reader_rust__workspaces__package -.-> crate__ikarita_reader_rust__workspaces__targets
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
