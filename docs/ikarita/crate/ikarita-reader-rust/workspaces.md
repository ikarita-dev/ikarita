---
type: Part
title: "module ikarita-reader-rust::workspaces"
description: "Finds which crates and workspaces the repository has, from its Cargo.toml files alone and with no cargo."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-rust`](../ikarita-reader-rust.md) › module `ikarita-reader-rust::workspaces`

# module `ikarita-reader-rust::workspaces`

- Kind: module
- Code: [`crates/reader-rust/src/workspaces.rs`](../../../../crates/reader-rust/src/workspaces.rs)

## What it does

The description file:

> Finds which crates and workspaces the repository has, from its Cargo.toml files alone and with no cargo. A file that cannot be read takes only its own package from the map.

Written by claude-code/claude-opus-5-6 on 2026-12-26, for commit 6165454. The code changed after this text.

The doc comment:

> The workspaces of the tree (04a, "How the reader finds its files"): each
> `Cargo.toml` with its workspace, as `cargo` finds them. A file that is
> broken takes only its own package from the map.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`crates/reader-rust/src/workspaces.rs:7`](../../../../crates/reader-rust/src/workspaces.rs#L7)
- [module `ikarita-reader-rust::manifest`](manifest.md) · approximate · 1 relation of a part inside · [`crates/reader-rust/src/workspaces/manifests.rs:11`](../../../../crates/reader-rust/src/workspaces/manifests.rs#L11)
- [module `ikarita-reader-rust::resolve`](resolve.md) · approximate · path in the code, and 1 relation of a part inside · [`crates/reader-rust/src/workspaces.rs:117`](../../../../crates/reader-rust/src/workspaces.rs#L117)

## Used by

- [module `ikarita-reader-rust::crates`](crates.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/crates.rs:10`](../../../../crates/reader-rust/src/crates.rs#L10)
- [module `ikarita-reader-rust::entries`](entries.md) · approximate · path in the code · [`crates/reader-rust/src/entries.rs:87`](../../../../crates/reader-rust/src/entries.rs#L87)

Indirect: 14 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__crates["module crates"]
  crate__ikarita_reader_rust__entries["module entries"]
  crate__ikarita_reader_rust__manifest["module manifest"]
  crate__ikarita_reader_rust__resolve["module resolve"]
  crate__ikarita_reader_rust__workspaces["module workspaces"]:::this
  crate__ikarita_reader_rust__crates -.-> crate__ikarita_reader_rust__workspaces
  crate__ikarita_reader_rust__entries -.-> crate__ikarita_reader_rust__workspaces
  crate__ikarita_reader_rust__workspaces -.-> crate__ikarita_model
  crate__ikarita_reader_rust__workspaces -.-> crate__ikarita_reader_rust__manifest
  crate__ikarita_reader_rust__workspaces -.-> crate__ikarita_reader_rust__resolve
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 7 parts inside, 3 related parts outside and 14 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__manifest["module manifest"]:::outside
  crate__ikarita_reader_rust__resolve["module resolve"]:::outside
  subgraph crate__ikarita_reader_rust__workspaces ["module workspaces"]
    crate__ikarita_reader_rust__workspaces__glob["module glob"]
    crate__ikarita_reader_rust__workspaces__manifests["module manifests"]
    crate__ikarita_reader_rust__workspaces__members["module members"]
    crate__ikarita_reader_rust__workspaces__package["module package"]
    crate__ikarita_reader_rust__workspaces__paths["module paths"]
    crate__ikarita_reader_rust__workspaces__require["module require"]
    crate__ikarita_reader_rust__workspaces__targets["module targets"]
  end
  crate__ikarita_reader_rust__workspaces__manifests -.-> crate__ikarita_reader_rust__manifest
  crate__ikarita_reader_rust__workspaces__members -.-> crate__ikarita_model
  crate__ikarita_reader_rust__workspaces__members -.-> crate__ikarita_reader_rust__resolve
  crate__ikarita_reader_rust__workspaces__members -.-> crate__ikarita_reader_rust__workspaces__glob
  crate__ikarita_reader_rust__workspaces__members -.-> crate__ikarita_reader_rust__workspaces__manifests
  crate__ikarita_reader_rust__workspaces__members -.-> crate__ikarita_reader_rust__workspaces__package
  crate__ikarita_reader_rust__workspaces__members -.-> crate__ikarita_reader_rust__workspaces__paths
  crate__ikarita_reader_rust__workspaces__package -.-> crate__ikarita_model
  crate__ikarita_reader_rust__workspaces__package -.-> crate__ikarita_reader_rust__workspaces__manifests
  crate__ikarita_reader_rust__workspaces__package -.-> crate__ikarita_reader_rust__workspaces__paths
  crate__ikarita_reader_rust__workspaces__package -.-> crate__ikarita_reader_rust__workspaces__require
  crate__ikarita_reader_rust__workspaces__package -.-> crate__ikarita_reader_rust__workspaces__targets
  crate__ikarita_reader_rust__workspaces__targets -.-> crate__ikarita_reader_rust__workspaces__manifests
  crate__ikarita_reader_rust__workspaces__targets -.-> crate__ikarita_reader_rust__workspaces__paths
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-rust::workspaces::members`](workspaces/members.md) · Finds the workspace of a package and the members of a workspace, in the order of cargo. · uses 6, used by 0

### Row 2

- [module `ikarita-reader-rust::workspaces::package`](workspaces/package.md) · Makes a package with its description and its dependencies, also the values that it takes from its workspace. · uses 5, used by 1

### Row 3

- [module `ikarita-reader-rust::workspaces::glob`](workspaces/glob.md) · Tells which folders a pattern of the workspace members names, for example crates/*. · uses 0, used by 1
- [module `ikarita-reader-rust::workspaces::manifests`](workspaces/manifests.md) · Reads each Cargo.toml one time, and says why one cannot be read: broken, a template, or no text. · uses 1, used by 3
- [module `ikarita-reader-rust::workspaces::paths`](workspaces/paths.md) · Turns a path that a Cargo.toml writes into a path of the repository, through symbolic links and the spelling of macOS. · uses 0, used by 3
- [module `ikarita-reader-rust::workspaces::require`](workspaces/require.md) · Writes the version of a dependency in the one form of cargo, so that 1.2 and ^1.2 look the same on the map. · uses 0, used by 1
- [module `ikarita-reader-rust::workspaces::targets`](workspaces/targets.md) · Finds the library, the programs and the other targets of a crate from its Cargo.toml and its files, with the rules of cargo. · uses 2, used by 1
