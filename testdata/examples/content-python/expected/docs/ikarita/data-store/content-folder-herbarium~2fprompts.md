---
type: Part
title: "content folder herbarium/prompts"
description: "Content folder: files `2 .md`."
x-ikarita-format: "1"
---

[Map](../README.md) › content folder `herbarium/prompts`

# content folder `herbarium/prompts`

- Kind: content folder
- Code: [`herbarium/prompts/`](../../../herbarium/prompts/)

## Used for

`herbarium › herbarium ›`

- [Python file `herbarium/stories.py`](../python-app/@root/herbarium/stories~2epy.md): Writes the story of a plant with a prompt from the folder prompts. Reads `herbarium/prompts`.

## What it does

- Files: `2 .md`
- Shown at (approximate): `GET /plants/{name}/story, POST /plants`

## Uses

None.

## Used by

- [FastAPI app `herbarium`](../python-app/@root.md) · approximate · reads `herbarium/prompts`, 1 relation of a part inside · [`herbarium/stories.py:10`](../../../herbarium/stories.py#L10)

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_herbarium_T2fprompts[("content folder herbarium/prompts")]:::this
  python_app___Aroot("FastAPI app herbarium · website")
  python_app___Aroot -.-> data_store__content_folder_herbarium_T2fprompts
  classDef this stroke-width:3px
```
