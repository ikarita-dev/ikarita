---
type: Part
title: "content folder crates/api/data"
description: "Content folder: files `1 .json`."
x-ikarita-format: "1"
---

[Map](../README.md) › content folder `crates/api/data`

# content folder `crates/api/data`

- Kind: content folder
- Code: [`crates/api/data/`](../../../crates/api/data/)

## Used for

`api ›`

- [module `api::plants`](../crate/api/plants.md): The plants of the garden. Reads `crates/api/data`.

## What it does

- Files: `1 .json`
- Shown at (approximate): `GET /plants/{name}`

## Uses

None.

## Used by

- [crate `api`](../crate/api.md) · approximate · reads `crates/api/data`, 1 relation of a part inside · [`crates/api/src/plants.rs:5`](../../../crates/api/src/plants.rs#L5)

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_crates_T2fapi_T2fdata[("content folder crates/api/data")]:::this
  crate__api("crate api · binary")
  crate__api -.-> data_store__content_folder_crates_T2fapi_T2fdata
  classDef this stroke-width:3px
```
