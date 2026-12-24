---
type: Part
title: "module api::plants"
description: "The plants of the garden."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `api`](../api.md) › module `api::plants`

# module `api::plants`

- Kind: module
- Code: [`crates/api/src/plants.rs`](../../../../crates/api/src/plants.rs)

## What it does

> The plants of the garden.

## Entry points and pages

- REST `GET /plants/{name}` · [`crates/api/src/main.rs:12`](../../../../crates/api/src/main.rs#L12)

## Uses

- [content folder `content`](../../data-store/content-folder-content.md) · approximate · reads `content` · [`crates/api/src/plants.rs:8`](../../../../crates/api/src/plants.rs#L8)
- [content folder `crates/api/data`](../../data-store/content-folder-crates~2fapi~2fdata.md) · approximate · reads `crates/api/data` · [`crates/api/src/plants.rs:5`](../../../../crates/api/src/plants.rs#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]:::outside
  data_store__content_folder_crates_T2fapi_T2fdata[("content folder crates/api/data")]:::outside
  crate__api__plants["module plants"]:::this
  crate__api__plants -.-> data_store__content_folder_content
  crate__api__plants -.-> data_store__content_folder_crates_T2fapi_T2fdata
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
