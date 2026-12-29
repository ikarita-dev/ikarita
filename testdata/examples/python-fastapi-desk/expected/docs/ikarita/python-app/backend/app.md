---
type: Part
title: "folder backend/app"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [FastAPI app `backend`](../backend.md) › folder `backend/app`

# folder `backend/app`

- Kind: folder
- Code: [`backend/app/__init__.py`](../../../../backend/app/__init__.py)

## What it does

No description yet.

## Entry points and pages

- REST `GET /api/v1/agents/` · [FastAPI router `backend/app/api/routes/agents.py`](app/api/routes/agents~2epy.md) · [`backend/app/api/routes/agents.py:9`](../../../../backend/app/api/routes/agents.py#L9)
- REST `GET /api/v1/tickets/{ticket_id}` · [FastAPI router `backend/app/api/routes/tickets.py`](app/api/routes/tickets~2epy.md) · [`backend/app/api/routes/tickets.py:13`](../../../../backend/app/api/routes/tickets.py#L13)

## Uses

- [PostgreSQL database `PostgreSQL`](../../data-store/database-postgresql.md) · exact · 2 relations of parts inside · [`backend/app/core/db.py:1`](../../../../backend/app/core/db.py#L1)

## Used by

- [Vite website `frontend`](../../js-app/frontend.md) · approximate · 1 relation of a part inside · [`frontend/src/tickets.ts:2`](../../../../frontend/src/tickets.ts#L2)

## Addresses to check

- `crud.py`: `/api/v1/agents/`, `/api/v1/tickets/{ticket_id}`
- `main.py`: `/api/v1/agents/`, `/api/v1/tickets/{ticket_id}`

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  js_app__frontend("Vite website frontend"):::outside
  python_app__backend__app["folder app"]:::this
  js_app__frontend -.-> python_app__backend__app
  python_app__backend__app --> data_store__database_postgresql
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 6 parts inside, 2 related parts outside and 9 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  js_app__frontend("Vite website frontend"):::outside
  subgraph python_app__backend__app ["folder app"]
    python_app__backend__app__crud_T2epy["Python file crud.py"]
    python_app__backend__app__main_T2epy["Python file main.py"]
    python_app__backend__app__models_T2epy["database models models.py"]
    python_app__backend__app__api["folder api"]
    python_app__backend__app__core["folder core"]
    python_app__backend__app__static["static folder static"]
  end
  js_app__frontend -.-> python_app__backend__app__api
  python_app__backend__app__crud_T2epy --> python_app__backend__app__models_T2epy
  python_app__backend__app__main_T2epy --> python_app__backend__app__api
  python_app__backend__app__main_T2epy --> python_app__backend__app__core
  python_app__backend__app__models_T2epy --> data_store__database_postgresql
  python_app__backend__app__api --> python_app__backend__app__crud_T2epy
  python_app__backend__app__api --> python_app__backend__app__models_T2epy
  python_app__backend__app__api --> python_app__backend__app__core
  python_app__backend__app__core --> data_store__database_postgresql
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `backend/app/main.py`](app/main~2epy.md) · The API of the help desk. · uses 2, used by 0
- [static folder `backend/app/static`](app/static.md) · Static folder: files `1 .css`. · uses 0, used by 0

### Row 2

- [folder `backend/app/api`](app/api.md) · No description yet. · uses 3, used by 2

### Row 3

- [Python file `backend/app/crud.py`](app/crud~2epy.md) · No description yet. · uses 1, used by 1
- [database models `backend/app/models.py`](app/models~2epy.md) · The tables of the desk: agents and tickets. · uses 1, used by 2
- [folder `backend/app/core`](app/core.md) · No description yet. · uses 1, used by 2
