---
type: Part
title: "FastAPI router backend/app/api/main.py"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [FastAPI app `backend`](../../../backend.md) › [folder `backend/app`](../../app.md) › [folder `backend/app/api`](../api.md) › FastAPI router `backend/app/api/main.py`

# FastAPI router `backend/app/api/main.py`

- Kind: FastAPI router
- Code: [`backend/app/api/main.py`](../../../../../../backend/app/api/main.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [folder `backend/app/api/routes`](routes.md) · exact · 2 relations of parts inside · [`backend/app/api/main.py:3`](../../../../../../backend/app/api/main.py#L3)

Indirect: 3 more parts, through the parts above.

## Used by

- [Python file `backend/app/main.py`](../main~2epy.md) · exact · import · [`backend/app/main.py:6`](../../../../../../backend/app/main.py#L6)

## Addresses to check

- `/api/v1/agents/`, `/api/v1/tickets/{ticket_id}`

## Neighbours

```mermaid
flowchart TB
  python_app__backend__app__api__main_T2epy["FastAPI router main.py"]:::this
  python_app__backend__app__main_T2epy["Python file main.py"]:::outside
  python_app__backend__app__api__routes["folder routes"]
  python_app__backend__app__api__main_T2epy --> python_app__backend__app__api__routes
  python_app__backend__app__main_T2epy --> python_app__backend__app__api__main_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
