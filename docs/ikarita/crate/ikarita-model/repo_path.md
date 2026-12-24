---
type: Part
title: "module ikarita-model::repo_path"
description: "The paths of a repository for a reader: the folder and the name of a path, a path from a folder, and the folders that each reader skips."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-model`](../ikarita-model.md) › module `ikarita-model::repo_path`

# module `ikarita-model::repo_path`

- Kind: module
- Code: [`crates/model/src/repo_path.rs`](../../../../crates/model/src/repo_path.rs)

## What it does

> The paths of a repository for a reader: the folder and the name of a path, a path from a folder, and the folders that each reader skips.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 09b3bdb.

## Entry points and pages

None.

## Uses

None.

## Used by

- [crate `ikarita-core`](../ikarita-core.md) · approximate · 1 relation of a part inside · [`crates/core/src/folder_parts/served.rs:8`](../../../../crates/core/src/folder_parts/served.rs#L8)
- [crate `ikarita-reader-php`](../ikarita-reader-php.md) · approximate · 1 relation of a part inside · [`crates/reader-php/src/paths.rs:2`](../../../../crates/reader-php/src/paths.rs#L2)
- [crate `ikarita-reader-python`](../ikarita-reader-python.md) · approximate · 1 relation of a part inside · [`crates/reader-python/src/paths.rs:4`](../../../../crates/reader-python/src/paths.rs#L4)
- [crate `ikarita-reader-ruby`](../ikarita-reader-ruby.md) · approximate · 1 relation of a part inside · [`crates/reader-ruby/src/paths.rs:4`](../../../../crates/reader-ruby/src/paths.rs#L4)
- [module `ikarita-model::folder_call`](folder_call.md) · approximate · `use` line · [`crates/model/src/folder_call.rs:12`](../../../../crates/model/src/folder_call.rs#L12)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core("crate ikarita-core · library"):::outside
  crate__ikarita_reader_php("crate ikarita-reader-php · library"):::outside
  crate__ikarita_reader_python("crate ikarita-reader-python · library"):::outside
  crate__ikarita_reader_ruby("crate ikarita-reader-ruby · library"):::outside
  crate__ikarita_model__folder_Ucall["module folder_call"]
  crate__ikarita_model__repo_Upath["module repo_path"]:::this
  crate__ikarita_core -.-> crate__ikarita_model__repo_Upath
  crate__ikarita_reader_php -.-> crate__ikarita_model__repo_Upath
  crate__ikarita_reader_python -.-> crate__ikarita_model__repo_Upath
  crate__ikarita_reader_ruby -.-> crate__ikarita_model__repo_Upath
  crate__ikarita_model__folder_Ucall -.-> crate__ikarita_model__repo_Upath
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
