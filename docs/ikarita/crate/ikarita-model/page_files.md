---
type: Part
title: "module ikarita-model::page_files"
description: "The files that a page asks from its own site (33d, \"The templates and the scripts\"): the scripts and the styles of a static folder."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-model`](../ikarita-model.md) › module `ikarita-model::page_files`

# module `ikarita-model::page_files`

- Kind: module
- Code: [`crates/model/src/page_files.rs`](../../../../crates/model/src/page_files.rs)

## What it does

> The files that a page asks from its own site (33d, "The templates and
> the scripts"): the scripts and the styles of a static folder. The
> readers of each language with templates use it.

## Entry points and pages

None.

## Uses

- [module `ikarita-model::folder_call`](folder_call.md) · approximate · `use` line · [`crates/model/src/page_files.rs:5`](../../../../crates/model/src/page_files.rs#L5)
- [module `ikarita-model::folder_part`](folder_part.md) · approximate · `use` line · [`crates/model/src/page_files.rs:6`](../../../../crates/model/src/page_files.rs#L6)
- [module `ikarita-model::repo_path`](repo_path.md) · approximate · `use` line · [`crates/model/src/page_files.rs:7`](../../../../crates/model/src/page_files.rs#L7)

Indirect: 6 more parts, through the parts above.

## Used by

- [crate `ikarita-reader-go`](../ikarita-reader-go.md) · approximate · 1 relation of a part inside · [`crates/reader-go/src/request/templates.rs:7`](../../../../crates/reader-go/src/request/templates.rs#L7)
- [crate `ikarita-reader-rust`](../ikarita-reader-rust.md) · approximate · 2 relations of parts inside · [`crates/reader-rust/src/request/follow/values/run.rs:63`](../../../../crates/reader-rust/src/request/follow/values/run.rs#L63)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_go("crate ikarita-reader-go · library"):::outside
  crate__ikarita_reader_rust("crate ikarita-reader-rust · library"):::outside
  crate__ikarita_model__folder_Ucall["module folder_call"]
  crate__ikarita_model__folder_Upart["module folder_part"]
  crate__ikarita_model__page_Ufiles["module page_files"]:::this
  crate__ikarita_model__repo_Upath["module repo_path"]
  crate__ikarita_reader_go -.-> crate__ikarita_model__page_Ufiles
  crate__ikarita_reader_rust -.-> crate__ikarita_model__page_Ufiles
  crate__ikarita_model__page_Ufiles -.-> crate__ikarita_model__folder_Ucall
  crate__ikarita_model__page_Ufiles -.-> crate__ikarita_model__folder_Upart
  crate__ikarita_model__page_Ufiles -.-> crate__ikarita_model__repo_Upath
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
