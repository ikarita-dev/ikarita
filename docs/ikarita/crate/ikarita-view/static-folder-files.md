---
type: Part
title: "static folder crates/view/files"
description: "Static folder: files `49 .js, 17 .css, 1 .html`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-view`](../ikarita-view.md) › static folder `crates/view/files`

# static folder `crates/view/files`

- Kind: static folder
- Code: [`crates/view/files/`](../../../../crates/view/files/)

## What it does

- Files: `49 .js, 17 .css, 1 .html`
- Folders: `css, js, phone, served`

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-view::phone`](phone.md) · exact · serves `crates/view/files`, reads `files` · [`crates/view/src/phone.rs:17`](../../../../crates/view/src/phone.rs#L17)
- [module `ikarita-view::served`](served.md) · exact · serves `crates/view/files`, reads `files` · [`crates/view/src/served.rs:49`](../../../../crates/view/src/served.rs#L49)

Indirect: 4 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_view__phone["module phone"]
  crate__ikarita_view__served["module served"]
  crate__ikarita_view__static_folder_files["static folder files"]:::this
  crate__ikarita_view__phone --> crate__ikarita_view__static_folder_files
  crate__ikarita_view__served --> crate__ikarita_view__static_folder_files
  classDef this stroke-width:3px
```
