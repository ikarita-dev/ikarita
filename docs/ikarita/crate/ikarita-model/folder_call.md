---
type: Part
title: "module ikarita-model::folder_call"
description: "The folders that compiled code reads or serves (28a, \"The second release\"): from the calls of a Go or a Rust file to the paths that it reads, the folders that it serves, and the entries of a path that the map cannot know."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-model`](../ikarita-model.md) › module `ikarita-model::folder_call`

# module `ikarita-model::folder_call`

- Kind: module
- Code: [`crates/model/src/folder_call.rs`](../../../../crates/model/src/folder_call.rs)

## What it does

> The folders that compiled code reads or serves (28a, "The second release"): from the calls of a Go or a Rust file to the paths that it reads, the folders that it serves, and the entries of a path that the map cannot know.
>
> The Go reader and the Rust reader give each call with the folders where
> its path can start. The rules after that are the same for both: which
> folder it is, and which folder is no content.

## Entry points and pages

None.

## Uses

- [module `ikarita-model::folder_part`](folder_part.md) · approximate · `use` line · [`crates/model/src/folder_call.rs:9`](../../../../crates/model/src/folder_call.rs#L9)
- [module `ikarita-model::map`](map.md) · approximate · `use` line, path in the code · [`crates/model/src/folder_call.rs:11`](../../../../crates/model/src/folder_call.rs#L11)
- [module `ikarita-model::repo_path`](repo_path.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/model/src/folder_call.rs:12`](../../../../crates/model/src/folder_call.rs#L12)
- [module `ikarita-model::stable_name`](stable_name.md) · approximate · `use` line · [`crates/model/src/folder_call.rs:13`](../../../../crates/model/src/folder_call.rs#L13)

Indirect: 4 more parts, through the parts above.

## Used by

- [module `ikarita-model::page_files`](page_files.md) · approximate · `use` line · [`crates/model/src/page_files.rs:5`](../../../../crates/model/src/page_files.rs#L5)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model__folder_Ucall["module folder_call"]:::this
  crate__ikarita_model__folder_Upart["module folder_part"]
  crate__ikarita_model__map["module map"]
  crate__ikarita_model__page_Ufiles["module page_files"]
  crate__ikarita_model__repo_Upath["module repo_path"]
  crate__ikarita_model__stable_Uname["module stable_name"]
  crate__ikarita_model__folder_Ucall -.-> crate__ikarita_model__folder_Upart
  crate__ikarita_model__folder_Ucall -.-> crate__ikarita_model__map
  crate__ikarita_model__folder_Ucall -.-> crate__ikarita_model__repo_Upath
  crate__ikarita_model__folder_Ucall -.-> crate__ikarita_model__stable_Uname
  crate__ikarita_model__page_Ufiles -.-> crate__ikarita_model__folder_Ucall
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  crate__ikarita_model__repo_Upath["module repo_path"]:::outside
  subgraph crate__ikarita_model__folder_Ucall ["module folder_call"]
    crate__ikarita_model__folder_Ucall__listed["module listed"]
  end
  crate__ikarita_model__folder_Ucall__listed -.-> crate__ikarita_model__repo_Upath
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-model::folder_call::listed`](folder_call/listed.md) · What a folder of the repository holds, for the calls of Go and Rust code (28a, D717): which folder is no content, which one no app serves, and which one a browser reads. · uses 1, used by 0
