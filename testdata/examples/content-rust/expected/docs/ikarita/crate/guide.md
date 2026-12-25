---
type: Part
title: "crate guide"
description: "The guide of the gardener."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `guide`

# crate `guide`

- Kind: crate
- Output: library
- Code: [`crates/guide/src/lib.rs`](../../../crates/guide/src/lib.rs)

## What it does

> The guide of the gardener.

## Entry points and pages

None.

## Uses

- [content folder `crates/guide/tips`](../data-store/content-folder-crates~2fguide~2ftips.md) · approximate · reads `crates/guide/tips` · [`crates/guide/src/lib.rs:6`](../../../crates/guide/src/lib.rs#L6)

## Used by

- [crate `api`](api.md) · exact · Cargo dependency, path in the code · [`crates/api/Cargo.toml:10`](../../../crates/api/Cargo.toml#L10)

## Addresses to check

- `/tips`

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_crates_T2fguide_T2ftips[("content folder crates/guide/tips")]
  crate__api("crate api · binary")
  crate__guide("crate guide · library"):::this
  crate__api --> crate__guide
  crate__guide -.-> data_store__content_folder_crates_T2fguide_T2ftips
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph crate__guide ["crate guide · library"]
    crate__guide__static_folder_files["static folder files"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [static folder `crates/guide/files`](guide/static-folder-files.md) · Static folder: files `1 .css`. · uses 0, used by 0
