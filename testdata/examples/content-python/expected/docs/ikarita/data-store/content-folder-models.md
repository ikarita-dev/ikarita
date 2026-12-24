---
type: Part
title: "content folder models"
description: "Content folder: files `1 .joblib`."
x-ikarita-format: "1"
---

[Map](../README.md) › content folder `models`

# content folder `models`

- Kind: content folder
- Code: [`models/`](../../../models/)

## Used for

`herbarium › herbarium ›`

- [Python file `herbarium/names.py`](../python-app/@root/herbarium/names~2epy.md): Names a plant with the trained model. Reads `models`.

## What it does

- Files: `1 .joblib`
- Shown at (approximate): `GET /plants/{name}/story, POST /plants`

## Uses

None.

## Used by

- [FastAPI app `herbarium`](../python-app/@root.md) · approximate · reads `models`, 1 relation of a part inside · [`herbarium/names.py:7`](../../../herbarium/names.py#L7)

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_models[("content folder models")]:::this
  python_app___Aroot("FastAPI app herbarium · website")
  python_app___Aroot -.-> data_store__content_folder_models
  classDef this stroke-width:3px
```
