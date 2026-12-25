---
type: Part
title: "content folder crates/view/files"
description: "Content folder: files `40 .js, 13 .css, 1 .html`."
x-ikarita-format: "1"
---

[Map](../README.md) › content folder `crates/view/files`

# content folder `crates/view/files`

- Kind: content folder
- Code: [`crates/view/files/`](../../../crates/view/files/)

## Used for

`ikarita-view ›`

- [module `ikarita-view::served`](../crate/ikarita-view/served.md): The parts of the page that need the local server: the edit of a description (29c; D526) and the text of a file (34a). Reads `crates/view/files`.

## What it does

- Files: `40 .js, 13 .css, 1 .html`
- Folders: `css, js, served`

## Uses

None.

## Used by

- [crate `ikarita-view`](../crate/ikarita-view.md) · approximate · reads `crates/view/files`, and reads `crates/view/files`, 1 relation of a part inside · [`crates/view/src/lib.rs:139`](../../../crates/view/src/lib.rs#L139)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_crates_T2fview_T2ffiles[("content folder crates/view/files")]:::this
  crate__ikarita_view("crate ikarita-view · library")
  crate__ikarita_view -.-> data_store__content_folder_crates_T2fview_T2ffiles
  classDef this stroke-width:3px
```
