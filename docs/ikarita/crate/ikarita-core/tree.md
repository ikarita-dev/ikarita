---
type: Part
title: "module ikarita-core::tree"
description: "Makes the list \"Parts\": the folders and files of the repository as GitHub lists them, with the row of each part and the reason of each folder with no box."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::tree`

# module `ikarita-core::tree`

- Kind: module
- Code: [`crates/core/src/tree.rs`](../../../../crates/core/src/tree.rs)

## What it does

The description file:

> Makes the list "Parts": the folders and files of the repository as GitHub lists them, with the row of each part and the reason of each folder with no box.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 94e2196.

The doc comment:

> The list "Parts" (12d, 33a): the tree of the folders and files of the
> repository as an editor shows it, the row of each part, and the reason
> of each folder and file with no box. The core keeps what the list needs
> beside the map data (`TreeFacts`), so the map data does not change
> (D751); `tree_rows` makes the rows for the page.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, and 5 relations of parts inside · [`crates/core/src/tree.rs:19`](../../../../crates/core/src/tree.rs#L19)
- [module `ikarita-core::build`](build.md) · approximate · 1 relation of a part inside · [`crates/core/src/tree/rows.rs:14`](../../../../crates/core/src/tree/rows.rs#L14)
- [module `ikarita-core::not_read`](not_read.md) · approximate · 1 relation of a part inside · [`crates/core/src/tree/reasons.rs:12`](../../../../crates/core/src/tree/reasons.rs#L12)
- [module `ikarita-core::run`](run.md) · approximate · 1 relation of a part inside · [`crates/core/src/tree/reasons.rs:13`](../../../../crates/core/src/tree/reasons.rs#L13)

Indirect: 23 more parts, through the parts above.

## Used by

- [module `ikarita-core::build`](build.md) · approximate · `use` line, path in the code · [`crates/core/src/build.rs:30`](../../../../crates/core/src/build.rs#L30)
- [module `ikarita-core::request`](request.md) · approximate · 1 relation of a part inside · [`crates/core/src/request/head.rs:9`](../../../../crates/core/src/request/head.rs#L9)

Indirect: 21 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__build["module build"]
  crate__ikarita_core__not_Uread["module not_read"]
  crate__ikarita_core__request["module request"]
  crate__ikarita_core__run["module run"]
  crate__ikarita_core__tree["module tree"]:::this
  crate__ikarita_core__build -.-> crate__ikarita_core__tree
  crate__ikarita_core__request -.-> crate__ikarita_core__tree
  crate__ikarita_core__tree -.-> crate__ikarita_model
  crate__ikarita_core__tree -.-> crate__ikarita_core__build
  crate__ikarita_core__tree -.-> crate__ikarita_core__not_Uread
  crate__ikarita_core__tree -.-> crate__ikarita_core__run
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 6 parts inside, 4 related parts outside and 15 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__build["module build"]:::outside
  crate__ikarita_core__not_Uread["module not_read"]:::outside
  crate__ikarita_core__run["module run"]:::outside
  subgraph crate__ikarita_core__tree ["module tree"]
    crate__ikarita_core__tree__entries["module entries"]
    crate__ikarita_core__tree__homes["module homes"]
    crate__ikarita_core__tree__reasons["module reasons"]
    crate__ikarita_core__tree__rows["module rows"]
    crate__ikarita_core__tree__sums["module sums"]
    crate__ikarita_core__tree__words["module words"]
  end
  crate__ikarita_core__tree__entries -.-> crate__ikarita_core__tree__sums
  crate__ikarita_core__tree__homes -.-> crate__ikarita_model
  crate__ikarita_core__tree__reasons -.-> crate__ikarita_model
  crate__ikarita_core__tree__reasons -.-> crate__ikarita_core__not_Uread
  crate__ikarita_core__tree__reasons -.-> crate__ikarita_core__run
  crate__ikarita_core__tree__reasons -.-> crate__ikarita_core__tree__words
  crate__ikarita_core__tree__rows -.-> crate__ikarita_model
  crate__ikarita_core__tree__rows -.-> crate__ikarita_core__build
  crate__ikarita_core__tree__rows -.-> crate__ikarita_core__tree__entries
  crate__ikarita_core__tree__rows -.-> crate__ikarita_core__tree__homes
  crate__ikarita_core__tree__rows -.-> crate__ikarita_core__tree__sums
  crate__ikarita_core__tree__rows -.-> crate__ikarita_core__tree__words
  crate__ikarita_core__tree__sums -.-> crate__ikarita_model
  crate__ikarita_core__tree__sums -.-> crate__ikarita_core__tree__words
  crate__ikarita_core__tree__words -.-> crate__ikarita_model
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-core::tree::reasons`](tree/reasons.md) · Says for each file why it has no box: the reason of a reader, the part that has it, its folder or its name. · uses 4, used by 0
- [module `ikarita-core::tree::rows`](tree/rows.md) · Makes the rows of the list "Parts" with their parts, reasons and signs, and counts the files of the deepest folders of a very large repository. · uses 6, used by 0

### Row 2

- [module `ikarita-core::tree::entries`](tree/entries.md) · Holds what git gives for the list "Parts": each path with its change, in folders with the order of GitHub. · uses 1, used by 1

### Row 3

- [module `ikarita-core::tree::homes`](tree/homes.md) · Finds the row of each part in the list "Parts": its folder, its file or a row under one of them. · uses 1, used by 1
- [module `ikarita-core::tree::sums`](tree/sums.md) · Counts the reasons of the files of a folder and gives the reason of the folder. · uses 2, used by 2
- [module `ikarita-core::tree::words`](tree/words.md) · Holds the words of the reasons, and says what a file is by its name. · uses 1, used by 3
