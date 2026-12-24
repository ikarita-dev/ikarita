---
type: Part
title: "FastAPI app backend"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../README.md) › FastAPI app `backend`

# FastAPI app `backend`

- Kind: FastAPI app
- Output: website
- Code: [`backend/pyproject.toml`](../../../backend/pyproject.toml)
- Tags: `fastapi`, `pydantic`, `sqlmodel`

## What it does

No description yet.

Not on the map: 1 test, 2 scripts.

## Entry points and pages

- REST `GET /api/v1/agents/` · [FastAPI router `backend/app/api/routes/agents.py`](backend/app/api/routes/agents~2epy.md) · [`backend/app/api/routes/agents.py:9`](../../../backend/app/api/routes/agents.py#L9)
- REST `GET /api/v1/tickets/{ticket_id}` · [FastAPI router `backend/app/api/routes/tickets.py`](backend/app/api/routes/tickets~2epy.md) · [`backend/app/api/routes/tickets.py:13`](../../../backend/app/api/routes/tickets.py#L13)

## Uses

- [PostgreSQL database `PostgreSQL`](../data-store/database-postgresql.md) · exact · package `psycopg`, package `sqlmodel`, and 2 relations of parts inside · [`backend/pyproject.toml:3`](../../../backend/pyproject.toml#L3)

## Used by

- [Vite website `frontend`](../js-app/frontend.md) · approximate · 1 relation of a part inside · [`frontend/src/tickets.ts:2`](../../../frontend/src/tickets.ts#L2)

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  js_app__frontend("Vite website frontend")
  python_app__backend("FastAPI app backend · website"):::this
  js_app__frontend -.-> python_app__backend
  python_app__backend --> data_store__database_postgresql
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  js_app__frontend("Vite website frontend"):::outside
  subgraph python_app__backend ["FastAPI app backend · website"]
    python_app__backend__app["folder app"]
  end
  js_app__frontend -.-> python_app__backend__app
  python_app__backend__app --> data_store__database_postgresql
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `backend/app`](backend/app.md) · No description yet. · uses 1, used by 1
