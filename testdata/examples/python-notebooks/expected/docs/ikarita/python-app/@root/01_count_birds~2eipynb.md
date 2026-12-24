---
type: Part
title: "notebook 01_count_birds.ipynb"
description: "Count the birds"
x-ikarita-format: "1"
---

[Map](../../README.md) › [Python notebooks `.`](../@root.md) › notebook `01_count_birds.ipynb`

# notebook `01_count_birds.ipynb`

- Kind: notebook
- Code: [`01_count_birds.ipynb`](../../../../01_count_birds.ipynb)

## What it does

> Count the birds
>
> This lesson counts the birds of one lake. It needs no other lesson.

## Entry points and pages

None.

## Uses

- [content folder `data`](../../data-store/content-folder-data.md) · approximate · reads `data` · [`01_count_birds.ipynb:37`](../../../../01_count_birds.ipynb#L37)
- [folder `lib`](lib.md) · exact · 1 relation of a part inside · [`01_count_birds.ipynb:19`](../../../../01_count_birds.ipynb#L19)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_data[("content folder data")]:::outside
  python_app___Aroot__lib["folder lib"]
  python_app___Aroot__01_Ucount_Ubirds_T2eipynb["notebook 01_count_birds.ipynb"]:::this
  python_app___Aroot__01_Ucount_Ubirds_T2eipynb -.-> data_store__content_folder_data
  python_app___Aroot__01_Ucount_Ubirds_T2eipynb --> python_app___Aroot__lib
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
