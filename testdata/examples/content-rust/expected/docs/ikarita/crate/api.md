---
type: Part
title: "crate api"
description: "The server of the garden."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `api`

# crate `api`

- Kind: crate
- Output: binary
- Code: [`crates/api/src/main.rs`](../../../crates/api/src/main.rs)
- Tags: `axum`

## What it does

> The server of the garden.

## Entry points and pages

- REST `GET /plants/{name}` · [module `api::plants`](api/plants.md) · [`crates/api/src/main.rs:12`](../../../crates/api/src/main.rs#L12)
- REST `GET /tips` · [`crates/api/src/main.rs:13`](../../../crates/api/src/main.rs#L13)

## Uses

- [content folder `content`](../data-store/content-folder-content.md) · approximate · reads `content`, 1 relation of a part inside · [`crates/api/src/plants.rs:8`](../../../crates/api/src/plants.rs#L8)
- [content folder `crates/api/data`](../data-store/content-folder-crates~2fapi~2fdata.md) · approximate · reads `crates/api/data`, 1 relation of a part inside · [`crates/api/src/plants.rs:5`](../../../crates/api/src/plants.rs#L5)
- [crate `guide`](guide.md) · exact · Cargo dependency, path in the code · [`crates/api/Cargo.toml:10`](../../../crates/api/Cargo.toml#L10)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]
  data_store__content_folder_crates_T2fapi_T2fdata[("content folder crates/api/data")]
  crate__api("crate api · binary"):::this
  crate__guide("crate guide · library")
  crate__api -.-> data_store__content_folder_content
  crate__api -.-> data_store__content_folder_crates_T2fapi_T2fdata
  crate__api --> crate__guide
  classDef this stroke-width:3px
```

## Inside

This part has 3 parts inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]:::outside
  data_store__content_folder_crates_T2fapi_T2fdata[("content folder crates/api/data")]:::outside
  subgraph crate__api ["crate api · binary"]
    crate__api__plants["module plants"]
    crate__api__static_folder_assets["static folder assets"]
    crate__api__static_folder_site["static folder site"]
  end
  crate__api__plants -.-> data_store__content_folder_content
  crate__api__plants -.-> data_store__content_folder_crates_T2fapi_T2fdata
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `api::plants`](api/plants.md) · The plants of the garden. · uses 2, used by 0
- [static folder `assets`](api/static-folder-assets.md) · Static folder: files `1 .css`. · uses 0, used by 0
- [static folder `crates/api/site`](api/static-folder-site.md) · Static folder: files `1 .html`. · uses 0, used by 0
