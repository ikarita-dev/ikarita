---
type: Part
title: "FastAPI router backend/app/api/routes/agents.py"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [FastAPI app `backend`](../../../../backend.md) › [folder `backend/app`](../../../app.md) › [folder `backend/app/api`](../../api.md) › [folder `backend/app/api/routes`](../routes.md) › FastAPI router `backend/app/api/routes/agents.py`

# FastAPI router `backend/app/api/routes/agents.py`

- Kind: FastAPI router
- Code: [`backend/app/api/routes/agents.py`](../../../../../../../backend/app/api/routes/agents.py)

## What it does

No description yet.

## Entry points and pages

- REST `GET /api/v1/agents/` · [`backend/app/api/routes/agents.py:9`](../../../../../../../backend/app/api/routes/agents.py#L9)

## Uses

- [Python file `backend/app/crud.py`](../../crud~2epy.md) · exact · import · [`backend/app/api/routes/agents.py:10`](../../../../../../../backend/app/api/routes/agents.py#L10)
- [database models `backend/app/models.py`](../../models~2epy.md) · exact · import · [`backend/app/api/routes/agents.py:3`](../../../../../../../backend/app/api/routes/agents.py#L3)

## Used by

- [FastAPI router `backend/app/api/main.py`](../main~2epy.md) · exact · import · [`backend/app/api/main.py:3`](../../../../../../../backend/app/api/main.py#L3)

## Neighbours

```mermaid
flowchart TB
  python_app__backend__app__api__main_T2epy["FastAPI router main.py"]:::outside
  python_app__backend__app__api__routes__agents_T2epy["FastAPI router agents.py"]:::this
  python_app__backend__app__crud_T2epy["Python file crud.py"]:::outside
  python_app__backend__app__models_T2epy["database models models.py"]:::outside
  python_app__backend__app__api__main_T2epy --> python_app__backend__app__api__routes__agents_T2epy
  python_app__backend__app__api__routes__agents_T2epy --> python_app__backend__app__crud_T2epy
  python_app__backend__app__api__routes__agents_T2epy --> python_app__backend__app__models_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
