---
type: Part
title: "module ikarita-view::phone"
description: "The layout for a narrow screen (12h): `phone.css` and `phone.js`, which a page loads by their address only in a window under 1024 px, and the loader of them, `narrow.js`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-view`](../ikarita-view.md) › module `ikarita-view::phone`

# module `ikarita-view::phone`

- Kind: module
- Code: [`crates/view/src/phone.rs`](../../../../crates/view/src/phone.rs)

## What it does

> The layout for a narrow screen (12h): `phone.css` and `phone.js`, which a
> page loads by their address only in a window under 1024 px, and the loader
> of them, `narrow.js`. The page of the local server and the view of the
> share service have the loader in their head. A page in a file has none,
> because it has no address to load from.

## Entry points and pages

None.

## Uses

- [module `ikarita-view::comments`](comments.md) · approximate · `use` line, path in the code · [`crates/view/src/phone.rs:7`](../../../../crates/view/src/phone.rs#L7)
- [static folder `crates/view/files`](static-folder-files.md) · exact · serves `crates/view/files`, reads `files` · [`crates/view/src/phone.rs:17`](../../../../crates/view/src/phone.rs#L17)

## Used by

- [module `ikarita-view::served`](served.md) · approximate · `use` line, path in the code · [`crates/view/src/served.rs:20`](../../../../crates/view/src/served.rs#L20)
- [module `ikarita-view::service`](service.md) · approximate · `use` line, path in the code · [`crates/view/src/service.rs:6`](../../../../crates/view/src/service.rs#L6)

Indirect: 3 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_view__comments["module comments"]
  crate__ikarita_view__phone["module phone"]:::this
  crate__ikarita_view__served["module served"]
  crate__ikarita_view__service["module service"]
  crate__ikarita_view__static_folder_files["static folder files"]
  crate__ikarita_view__phone -.-> crate__ikarita_view__comments
  crate__ikarita_view__phone --> crate__ikarita_view__static_folder_files
  crate__ikarita_view__served -.-> crate__ikarita_view__phone
  crate__ikarita_view__service -.-> crate__ikarita_view__phone
  classDef this stroke-width:3px
```
