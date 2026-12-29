---
type: Part
title: "Python file backend/app/crud.py"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [FastAPI app `backend`](../../backend.md) › [folder `backend/app`](../app.md) › Python file `backend/app/crud.py`

# Python file `backend/app/crud.py`

- Kind: Python file
- Code: [`backend/app/crud.py`](../../../../../backend/app/crud.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [database models `backend/app/models.py`](models~2epy.md) · exact · import · [`backend/app/crud.py:1`](../../../../../backend/app/crud.py#L1)

Indirect: 1 more part, through the parts above.

## Used by

- [folder `backend/app/api`](api.md) · exact · 2 relations of parts inside · [`backend/app/api/routes/agents.py:10`](../../../../../backend/app/api/routes/agents.py#L10)

Indirect: 2 more parts, through the parts above.

## Addresses to check

- `/api/v1/agents/`, `/api/v1/tickets/{ticket_id}`

## Neighbours

```mermaid
flowchart TB
  python_app__backend__app__crud_T2epy["Python file crud.py"]:::this
  python_app__backend__app__models_T2epy["database models models.py"]
  python_app__backend__app__api["folder api"]
  python_app__backend__app__crud_T2epy --> python_app__backend__app__models_T2epy
  python_app__backend__app__api --> python_app__backend__app__crud_T2epy
  classDef this stroke-width:3px
```
