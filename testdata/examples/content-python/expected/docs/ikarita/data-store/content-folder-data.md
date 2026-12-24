---
type: Part
title: "content folder data"
description: "Content folder: files `1 .csv`."
x-ikarita-format: "1"
---

[Map](../README.md) › content folder `data`

# content folder `data`

- Kind: content folder
- Code: [`data/`](../../../data/)

## Used for

`herbarium › herbarium ›`

- [Python file `herbarium/names.py`](../python-app/@root/herbarium/names~2epy.md): Names a plant with the trained model. Reads `data`.

## What it does

- Files: `1 .csv`
- Shown at (approximate): `GET /plants/{name}/story, POST /plants`

## Uses

None.

## Used by

- [FastAPI app `herbarium`](../python-app/@root.md) · approximate · reads `data`, 1 relation of a part inside · [`herbarium/names.py:8`](../../../herbarium/names.py#L8)

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_data[("content folder data")]:::this
  python_app___Aroot("FastAPI app herbarium · website")
  python_app___Aroot -.-> data_store__content_folder_data
  classDef this stroke-width:3px
```
