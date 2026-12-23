---
type: Part
title: "Python file backend/app/core/config.py"
description: "The settings of the desk, from the environment."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [FastAPI app `backend`](../../../backend.md) › [folder `backend/app`](../../app.md) › [folder `backend/app/core`](../core.md) › Python file `backend/app/core/config.py`

# Python file `backend/app/core/config.py`

- Kind: Python file
- Code: [`backend/app/core/config.py`](../../../../../../backend/app/core/config.py)

## What it does

> The settings of the desk, from the environment.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Python file `backend/app/core/db.py`](db~2epy.md) · exact · import · [`backend/app/core/db.py:3`](../../../../../../backend/app/core/db.py#L3)
- [Python file `backend/app/main.py`](../main~2epy.md) · exact · import · [`backend/app/main.py:7`](../../../../../../backend/app/main.py#L7)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  python_app__backend__app__core__config_T2epy["Python file config.py"]:::this
  python_app__backend__app__core__db_T2epy["Python file db.py"]
  python_app__backend__app__main_T2epy["Python file main.py"]:::outside
  python_app__backend__app__core__db_T2epy --> python_app__backend__app__core__config_T2epy
  python_app__backend__app__main_T2epy --> python_app__backend__app__core__config_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
