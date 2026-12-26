---
type: Part
title: "static folder crates/view/files"
description: "Static folder: files `43 .js, 16 .css, 1 .html`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-view`](../ikarita-view.md) › static folder `crates/view/files`

# static folder `crates/view/files`

- Kind: static folder
- Code: [`crates/view/files/`](../../../../crates/view/files/)

## What it does

- Files: `43 .js, 16 .css, 1 .html`
- Folders: `css, js, served`

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-view::served`](served.md) · exact · serves `crates/view/files`, reads `files` · [`crates/view/src/served.rs:32`](../../../../crates/view/src/served.rs#L32)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_view__served["module served"]
  crate__ikarita_view__static_folder_files["static folder files"]:::this
  crate__ikarita_view__served --> crate__ikarita_view__static_folder_files
  classDef this stroke-width:3px
```
