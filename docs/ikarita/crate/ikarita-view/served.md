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
> holds them, so the limit of 224 000 bytes of each delivery stays (D336);
> each part has its own limit, with no minification.

## Entry points and pages

None.

## Uses

- [module `ikarita-view::comments`](comments.md) · approximate · path in the code · [`crates/view/src/served.rs:82`](../../../../crates/view/src/served.rs#L82)
- [module `ikarita-view::phone`](phone.md) · approximate · `use` line, path in the code · [`crates/view/src/served.rs:20`](../../../../crates/view/src/served.rs#L20)
- [static folder `crates/view/files`](static-folder-files.md) · exact · serves `crates/view/files`, reads `files` · [`crates/view/src/served.rs:49`](../../../../crates/view/src/served.rs#L49)

## Used by

- [crate `ikarita`](../ikarita.md) · approximate · 2 relations of parts inside · [`src/commands/open/served.rs:130`](../../../../src/commands/open/served.rs#L130)
- [module `ikarita-view::modes`](modes.md) · approximate · `use` line, path in the code · [`crates/view/src/modes.rs:3`](../../../../crates/view/src/modes.rs#L3)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita("crate ikarita · library, binary"):::outside
  crate__ikarita_view__comments["module comments"]
  crate__ikarita_view__modes["module modes"]
  crate__ikarita_view__phone["module phone"]
  crate__ikarita_view__served["module served"]:::this
  crate__ikarita_view__static_folder_files["static folder files"]
  crate__ikarita -.-> crate__ikarita_view__served
  crate__ikarita_view__modes -.-> crate__ikarita_view__served
  crate__ikarita_view__served -.-> crate__ikarita_view__comments
  crate__ikarita_view__served -.-> crate__ikarita_view__phone
  crate__ikarita_view__served --> crate__ikarita_view__static_folder_files
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
