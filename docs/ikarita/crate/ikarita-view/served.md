---
type: Part
title: "module ikarita-view::served"
description: "The parts of the page that need the local server: the edit of a description (29c; D526) and the text of a file (34a)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-view`](../ikarita-view.md) › module `ikarita-view::served`

# module `ikarita-view::served`

- Kind: module
- Code: [`crates/view/src/served.rs`](../../../../crates/view/src/served.rs)

## What it does

> The parts of the page that need the local server: the edit of a
> description (29c; D526) and the text of a file (34a). Only the server
> sends their scripts and styles, next to the page. No delivery of the page
> holds them, so the limit of 192 000 bytes of each delivery stays (D336);
> each part has its own limit, with no minification.

## Entry points and pages

None.

## Uses

- [content folder `crates/view/files`](../../data-store/content-folder-crates~2fview~2ffiles.md) · approximate · reads `crates/view/files` · [`crates/view/src/served.rs:15`](../../../../crates/view/src/served.rs#L15)
- [module `ikarita-view::comments`](comments.md) · approximate · path in the code · [`crates/view/src/served.rs:39`](../../../../crates/view/src/served.rs#L39)

## Used by

- [crate `ikarita`](../ikarita.md) · approximate · 2 relations of parts inside · [`src/commands/open/served.rs:71`](../../../../src/commands/open/served.rs#L71)

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_crates_T2fview_T2ffiles[("content folder crates/view/files")]:::outside
  crate__ikarita("crate ikarita · library, binary"):::outside
  crate__ikarita_view__comments["module comments"]
  crate__ikarita_view__served["module served"]:::this
  crate__ikarita -.-> crate__ikarita_view__served
  crate__ikarita_view__served -.-> data_store__content_folder_crates_T2fview_T2ffiles
  crate__ikarita_view__served -.-> crate__ikarita_view__comments
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
