---
type: Part
title: "Python file herbarium/names.py"
description: "Names a plant with the trained model."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [FastAPI app `herbarium`](../../@root.md) › [folder `herbarium`](../herbarium.md) › Python file `herbarium/names.py`

# Python file `herbarium/names.py`

- Kind: Python file
- Code: [`herbarium/names.py`](../../../../../herbarium/names.py)

## What it does

> Names a plant with the trained model.

## Entry points and pages

None.

## Uses

- [content folder `data`](../../../data-store/content-folder-data.md) · approximate · reads `data` · [`herbarium/names.py:8`](../../../../../herbarium/names.py#L8)
- [content folder `models`](../../../data-store/content-folder-models.md) · approximate · reads `models` · [`herbarium/names.py:7`](../../../../../herbarium/names.py#L7)
- [Python file `herbarium/config.py`](config~2epy.md) · exact · import · [`herbarium/names.py:5`](../../../../../herbarium/names.py#L5)

## Used by

- [Python file `herbarium/main.py`](main~2epy.md) · exact · import · [`herbarium/main.py:4`](../../../../../herbarium/main.py#L4)

## Addresses to check

- `/plants`

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_data[("content folder data")]:::outside
  data_store__content_folder_models[("content folder models")]:::outside
  python_app___Aroot__herbarium__config_T2epy["Python file config.py"]
  python_app___Aroot__herbarium__main_T2epy["Python file main.py"]
  python_app___Aroot__herbarium__names_T2epy["Python file names.py"]:::this
  python_app___Aroot__herbarium__main_T2epy --> python_app___Aroot__herbarium__names_T2epy
  python_app___Aroot__herbarium__names_T2epy -.-> data_store__content_folder_data
  python_app___Aroot__herbarium__names_T2epy -.-> data_store__content_folder_models
  python_app___Aroot__herbarium__names_T2epy --> python_app___Aroot__herbarium__config_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
