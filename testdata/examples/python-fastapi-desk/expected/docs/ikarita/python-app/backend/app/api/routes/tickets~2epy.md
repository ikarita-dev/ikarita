---
type: Part
title: "FastAPI router backend/app/api/routes/tickets.py"
description: "Opens, reads and closes the tickets."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [FastAPI app `backend`](../../../../backend.md) › [folder `backend/app`](../../../app.md) › [folder `backend/app/api`](../../api.md) › [folder `backend/app/api/routes`](../routes.md) › FastAPI router `backend/app/api/routes/tickets.py`

# FastAPI router `backend/app/api/routes/tickets.py`

- Kind: FastAPI router
- Code: [`backend/app/api/routes/tickets.py`](../../../../../../../backend/app/api/routes/tickets.py)

## What it does

> Opens, reads and closes the tickets.

## Entry points and pages

- REST `GET /api/v1/tickets/{ticket_id}` · [`backend/app/api/routes/tickets.py:13`](../../../../../../../backend/app/api/routes/tickets.py#L13)

## Uses

- [Python file `backend/app/crud.py`](../../crud~2epy.md) · exact · import · [`backend/app/api/routes/tickets.py:5`](../../../../../../../backend/app/api/routes/tickets.py#L5)
- [database models `backend/app/models.py`](../../models~2epy.md) · exact · import · [`backend/app/api/routes/tickets.py:7`](../../../../../../../backend/app/api/routes/tickets.py#L7)
- [folder `backend/app/core`](../../core.md) · exact · 1 relation of a part inside · [`backend/app/api/routes/tickets.py:6`](../../../../../../../backend/app/api/routes/tickets.py#L6)

## Used by

- [Vite website `frontend`](../../../../../js-app/frontend.md) · approximate · 1 relation of a part inside · [`frontend/src/tickets.ts:2`](../../../../../../../frontend/src/tickets.ts#L2)
- [FastAPI router `backend/app/api/main.py`](../main~2epy.md) · exact · import · [`backend/app/api/main.py:3`](../../../../../../../backend/app/api/main.py#L3)

## Neighbours

```mermaid
flowchart TB
  js_app__frontend("Vite website frontend"):::outside
  python_app__backend__app__api__main_T2epy["FastAPI router main.py"]:::outside
  python_app__backend__app__api__routes__tickets_T2epy["FastAPI router tickets.py"]:::this
  python_app__backend__app__crud_T2epy["Python file crud.py"]:::outside
  python_app__backend__app__models_T2epy["database models models.py"]:::outside
  python_app__backend__app__core["folder core"]:::outside
  js_app__frontend -.-> python_app__backend__app__api__routes__tickets_T2epy
  python_app__backend__app__api__main_T2epy --> python_app__backend__app__api__routes__tickets_T2epy
  python_app__backend__app__api__routes__tickets_T2epy --> python_app__backend__app__crud_T2epy
  python_app__backend__app__api__routes__tickets_T2epy --> python_app__backend__app__models_T2epy
  python_app__backend__app__api__routes__tickets_T2epy --> python_app__backend__app__core
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
