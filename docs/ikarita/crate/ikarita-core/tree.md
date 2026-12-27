---
type: Part
title: "module ikarita-core::tree"
description: "Makes the list \"Parts\": the folders and files of the repository as GitHub lists them, with the row of each part and the reason of each folder with no part."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::tree`

# module `ikarita-core::tree`

- Kind: module
- Code: [`crates/core/src/tree.rs`](../../../../crates/core/src/tree.rs)

## What it does

The description file:

> Makes the list "Parts": the folders and files of the repository as GitHub lists them, with the row of each part and the reason of each folder with no part. The quiet boxes of a picture come from the same rows.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit a90815d. The code changed after this text.

The doc comment:

> The list "Parts" (12d, 33a): the tree of the folders and files of the
> repository as an editor shows it, the row of each part, and the reason
> of each folder and file with no box. The core keeps what the list needs
> beside the map data (`TreeFacts`), so the map data does not change
> (D751); `tree_rows` makes the rows for the page.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, and 6 relations of parts inside · [`crates/core/src/tree.rs:20`](../../../../crates/core/src/tree.rs#L20)
- [module `ikarita-core::build`](build.md) · approximate · 1 relation of a part inside · [`crates/core/src/tree/rows.rs:14`](../../../../crates/core/src/tree/rows.rs#L14)
- [module `ikarita-core::not_read`](not_read.md) · approximate · 1 relation of a part inside · [`crates/core/src/tree/reasons.rs:14`](../../../../crates/core/src/tree/reasons.rs#L14)
- [module `ikarita-core::request`](request.md) · approximate · 1 relation of a part inside · [`crates/core/src/tree/reasons.rs:122`](../../../../crates/core/src/tree/reasons.rs#L122)
- [module `ikarita-core::run`](run.md) · approximate · 1 relation of a part inside · [`crates/core/src/tree/reasons.rs:15`](../../../../crates/core/src/tree/reasons.rs#L15)

Indirect: 26 more parts, through the parts above.

## Used by

- [module `ikarita-core::build`](build.md) · approximate · `use` line, path in the code · [`crates/core/src/build.rs:32`](../../../../crates/core/src/build.rs#L32)
- [module `ikarita-core::flow`](flow.md) · approximate · `use` line, and 4 relations of parts inside · [`crates/core/src/flow.rs:31`](../../../../crates/core/src/flow.rs#L31)
- [module `ikarita-core::levels`](levels.md) · approximate · `use` line · [`crates/core/src/levels.rs:19`](../../../../crates/core/src/levels.rs#L19)
- [module `ikarita-core::places`](places.md) · approximate · 1 relation of a part inside · [`crates/core/src/places/quiet.rs:8`](../../../../crates/core/src/places/quiet.rs#L8)
- [module `ikarita-core::request`](request.md) · approximate · 4 relations of parts inside · [`crates/core/src/request/deeper.rs:11`](../../../../crates/core/src/request/deeper.rs#L11)

Indirect: 23 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__build["module build"]
  crate__ikarita_core__flow["module flow"]
  crate__ikarita_core__levels["module levels"]
  crate__ikarita_core__not_Uread["module not_read"]
  crate__ikarita_core__places["module places"]
  crate__ikarita_core__request["module request"]
  crate__ikarita_core__run["module run"]
  crate__ikarita_core__tree["module tree"]:::this
  crate__ikarita_core__build -.-> crate__ikarita_core__tree
  crate__ikarita_core__flow -.-> crate__ikarita_core__tree
  crate__ikarita_core__levels -.-> crate__ikarita_core__tree
  crate__ikarita_core__places -.-> crate__ikarita_core__tree
  crate__ikarita_core__request -.-> crate__ikarita_core__tree
  crate__ikarita_core__tree -.-> crate__ikarita_model
  crate__ikarita_core__tree -.-> crate__ikarita_core__build
  crate__ikarita_core__tree -.-> crate__ikarita_core__not_Uread
  crate__ikarita_core__tree -.-> crate__ikarita_core__request
  crate__ikarita_core__tree -.-> crate__ikarita_core__run
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 7 parts inside, 5 related parts outside and 17 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-core::tree::reasons`](tree/reasons.md) · Says for each file why it has no part on the map: the reason of a reader, the part that has it, its folder or its name. · uses 5, used by 0
- [module `ikarita-core::tree::rows`](tree/rows.md) · Makes the rows of the list "Parts" with their parts, reasons and signs, and counts the files of the deepest folders of a very large repository. · uses 6, used by 0
- [module `ikarita-core::tree::tops`](tree/tops.md) · The folders at the top of an App or of the repository, as the rows of the list "Parts" have them (33a, D759): the picture shows a box for each one, with the name and the reason of its row. · uses 1, used by 0

### Row 2

- [module `ikarita-core::tree::entries`](tree/entries.md) · Holds what git gives for the list "Parts": each path with its change, in folders with the order of GitHub. · uses 1, used by 1

### Row 3

- [module `ikarita-core::tree::homes`](tree/homes.md) · Finds the row of each part in the list "Parts": its folder, its file or a row under one of them. · uses 1, used by 1
- [module `ikarita-core::tree::sums`](tree/sums.md) · Counts the reasons of the files of a folder and gives the reason of the folder, for example CI for .github/ with a workflow. · uses 2, used by 2
- [module `ikarita-core::tree::words`](tree/words.md) · Holds the words of the reasons, and says what a file is by its name. · uses 1, used by 4
