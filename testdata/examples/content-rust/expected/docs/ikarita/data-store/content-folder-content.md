---
type: Part
title: "content folder content"
description: "Content folder: files `2 .md`."
x-ikarita-format: "1"
---

[Map](../README.md) › content folder `content`

# content folder `content`

- Kind: content folder
- Code: [`content/`](../../../content/)

## Used for

`api ›`

- [module `api::plants`](../crate/api/plants.md): The plants of the garden. Reads `content`.

## What it does

- Files: `2 .md`
- Folders: `plants`
- Shown at (approximate): `GET /plants/{name}`

## Uses

None.

## Used by

- [crate `api`](../crate/api.md) · approximate · reads `content`, 1 relation of a part inside · [`crates/api/src/plants.rs:8`](../../../crates/api/src/plants.rs#L8)

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]:::this
  crate__api("crate api · binary")
  crate__api -.-> data_store__content_folder_content
  classDef this stroke-width:3px
```
