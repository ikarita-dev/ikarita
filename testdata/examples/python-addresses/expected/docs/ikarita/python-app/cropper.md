---
type: Part
title: "Flask app cropper"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../README.md) › Flask app `cropper`

# Flask app `cropper`

- Kind: Flask app
- Output: website
- Code: [`cropper/requirements.txt`](../../../cropper/requirements.txt)
- Tags: `flask`

## What it does

No description yet.

## Entry points and pages

- REST `POST /crop` · [Python file `cropper/app.py`](cropper/app~2epy.md) · [`cropper/app.py:8`](../../../cropper/app.py#L8)

## Uses

None.

## Used by

- [FastAPI app `web`](web.md) · approximate · 1 relation of a part inside · [`web/postcards/pictures.py:10`](../../../web/postcards/pictures.py#L10)

## Neighbours

```mermaid
flowchart TB
  python_app__cropper("Flask app cropper · website"):::this
  python_app__web("FastAPI app web · website")
  python_app__web -.-> python_app__cropper
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph python_app__cropper ["Flask app cropper · website"]
    python_app__cropper__app_T2epy["Python file app.py"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `cropper/app.py`](cropper/app~2epy.md) · Crops a picture. · uses 0, used by 0
