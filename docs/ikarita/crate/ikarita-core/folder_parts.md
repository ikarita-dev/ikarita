---
type: Part
title: "module ikarita-core::folder_parts"
description: "The content folders and the static folders (28a, 28b): one part for each folder that the code reads, the line of each read, the files and facts of the folder parts, and the folders with nothing in them, which are no part."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::folder_parts`

# module `ikarita-core::folder_parts`

- Kind: module
- Code: [`crates/core/src/folder_parts.rs`](../../../../crates/core/src/folder_parts.rs)

## What it does

> The content folders and the static folders (28a, 28b): one part for each folder that the code reads, the line of each read, the files and facts of the folder parts, and the folders with nothing in them, which are no part.
>
> A reader gives only the path that the code reads (`ReadFact`, D541):
> whether a folder holds code depends on the parts of all readers.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 4 relations of parts inside · [`crates/core/src/folder_parts.rs:9`](../../../../crates/core/src/folder_parts.rs#L9)
- [module `ikarita-core::hosted`](hosted.md) · approximate · 1 relation of a part inside · [`crates/core/src/folder_parts/served.rs:14`](../../../../crates/core/src/folder_parts/served.rs#L14)
- [module `ikarita-core::merge`](merge.md) · approximate · `use` line · [`crates/core/src/folder_parts.rs:13`](../../../../crates/core/src/folder_parts.rs#L13)
- [module `ikarita-core::run`](run.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/core/src/folder_parts.rs:14`](../../../../crates/core/src/folder_parts.rs#L14)
- [module `ikarita-core::served`](served.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/core/src/folder_parts.rs:15`](../../../../crates/core/src/folder_parts.rs#L15)

Indirect: 26 more parts, through the parts above.

## Used by

- [module `ikarita-core::build`](build.md) · approximate · `use` line, path in the code · [`crates/core/src/build.rs:18`](../../../../crates/core/src/build.rs#L18)
- [module `ikarita-core::check`](check.md) · approximate · `use` line · [`crates/core/src/check.rs:12`](../../../../crates/core/src/check.rs#L12)
- [module `ikarita-core::files`](files.md) · approximate · `use` line · [`crates/core/src/files.rs:9`](../../../../crates/core/src/files.rs#L9)
- [module `ikarita-core::flow`](flow.md) · approximate · 1 relation of a part inside · [`crates/core/src/flow/browser.rs:9`](../../../../crates/core/src/flow/browser.rs#L9)
- [module `ikarita-core::run`](run.md) · approximate · path in the code · [`crates/core/src/run.rs:106`](../../../../crates/core/src/run.rs#L106)
- [module `ikarita-core::served`](served.md) · approximate · `use` line · [`crates/core/src/served.rs:15`](../../../../crates/core/src/served.rs#L15)

Indirect: 21 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 3 parts inside, 4 related parts outside and 9 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__hosted["module hosted"]:::outside
  crate__ikarita_core__run["module run"]:::outside
  crate__ikarita_core__served["module served"]:::outside
  subgraph crate__ikarita_core__folder_Uparts ["module folder_parts"]
    crate__ikarita_core__folder_Uparts__held["module held"]
    crate__ikarita_core__folder_Uparts__holders["module holders"]
    crate__ikarita_core__folder_Uparts__served["module served"]
  end
  crate__ikarita_core__folder_Uparts__held -.-> crate__ikarita_model
  crate__ikarita_core__folder_Uparts__held -.-> crate__ikarita_core__run
  crate__ikarita_core__folder_Uparts__held -.-> crate__ikarita_core__served
  crate__ikarita_core__folder_Uparts__holders -.-> crate__ikarita_model
  crate__ikarita_core__folder_Uparts__served -.-> crate__ikarita_model
  crate__ikarita_core__folder_Uparts__served -.-> crate__ikarita_core__folder_Uparts__held
  crate__ikarita_core__folder_Uparts__served -.-> crate__ikarita_core__hosted
  crate__ikarita_core__folder_Uparts__served -.-> crate__ikarita_core__run
  crate__ikarita_core__folder_Uparts__served -.-> crate__ikarita_core__served
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-core::folder_parts::holders`](folder_parts/holders.md) · The facts of a folder of templates or of settings that holds only other folders (33b, need 5): the files of the folders below it, so that it needs no description. · uses 1, used by 0
- [module `ikarita-core::folder_parts::served`](folder_parts/served.md) · The static folder of a Go or Rust program and of a Worker (28a, "The second release"): one part inside the App that serves it, when the folder is in the repository, holds no code and is not a website of its own (D715). · uses 5, used by 0

### Row 2

- [module `ikarita-core::folder_parts::held`](folder_parts/held.md) · The static folder of a program that names its files one by one (28a, D717): `include_bytes!("../assets/static/app.js")`, often in a file that a build writes. · uses 3, used by 1
