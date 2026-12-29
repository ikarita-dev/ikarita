---
type: Part
title: "folder backend/app/api/routes"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [FastAPI app `backend`](../../../backend.md) › [folder `backend/app`](../../app.md) › [folder `backend/app/api`](../api.md) › folder `backend/app/api/routes`

# folder `backend/app/api/routes`

- Kind: folder
- Code: [`backend/app/api/routes/__init__.py`](../../../../../../backend/app/api/routes/__init__.py)

## What it does

No description yet.

## Entry points and pages

- REST `GET /api/v1/agents/` · [FastAPI router `backend/app/api/routes/agents.py`](routes/agents~2epy.md) · [`backend/app/api/routes/agents.py:9`](../../../../../../backend/app/api/routes/agents.py#L9)
- REST `GET /api/v1/tickets/{ticket_id}` · [FastAPI router `backend/app/api/routes/tickets.py`](routes/tickets~2epy.md) · [`backend/app/api/routes/tickets.py:13`](../../../../../../backend/app/api/routes/tickets.py#L13)

## Uses

- [Python file `backend/app/crud.py`](../crud~2epy.md) · exact · 2 relations of parts inside · [`backend/app/api/routes/agents.py:10`](../../../../../../backend/app/api/routes/agents.py#L10)
- [database models `backend/app/models.py`](../models~2epy.md) · exact · 2 relations of parts inside · [`backend/app/api/routes/agents.py:3`](../../../../../../backend/app/api/routes/agents.py#L3)
- [folder `backend/app/core`](../core.md) · exact · 1 relation of a part inside · [`backend/app/api/routes/tickets.py:6`](../../../../../../backend/app/api/routes/tickets.py#L6)

## Used by

- [Vite website `frontend`](../../../../js-app/frontend.md) · approximate · 1 relation of a part inside · [`frontend/src/tickets.ts:2`](../../../../../../frontend/src/tickets.ts#L2)
- [FastAPI router `backend/app/api/main.py`](main~2epy.md) · exact · 2 relations of parts inside · [`backend/app/api/main.py:3`](../../../../../../backend/app/api/main.py#L3)

Indirect: 1 more part, through the parts above.

## Addresses to check

- `agents.py`: `/api/v1/agents/`
- `tickets.py`: `/api/v1/tickets/{ticket_id}`

## Neighbours

```mermaid
flowchart TB
  js_app__frontend("Vite website frontend"):::outside
  python_app__backend__app__api__main_T2epy["FastAPI router main.py"]
  python_app__backend__app__crud_T2epy["Python file crud.py"]:::outside
  python_app__backend__app__models_T2epy["database models models.py"]:::outside
  python_app__backend__app__api__routes["folder routes"]:::this
  python_app__backend__app__core["folder core"]:::outside
  js_app__frontend -.-> python_app__backend__app__api__routes
  python_app__backend__app__api__main_T2epy --> python_app__backend__app__api__routes
  python_app__backend__app__api__routes --> python_app__backend__app__crud_T2epy
  python_app__backend__app__api__routes --> python_app__backend__app__models_T2epy
  python_app__backend__app__api__routes --> python_app__backend__app__core
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 5 related parts outside and 8 relations.

```mermaid
flowchart TB
  js_app__frontend("Vite website frontend"):::outside
  python_app__backend__app__api__main_T2epy["FastAPI router main.py"]:::outside
  python_app__backend__app__crud_T2epy["Python file crud.py"]:::outside
  python_app__backend__app__models_T2epy["database models models.py"]:::outside
  python_app__backend__app__core["folder core"]:::outside
  subgraph python_app__backend__app__api__routes ["folder routes"]
    python_app__backend__app__api__routes__agents_T2epy["FastAPI router agents.py"]
    python_app__backend__app__api__routes__tickets_T2epy["FastAPI router tickets.py"]
  end
  js_app__frontend -.-> python_app__backend__app__api__routes__tickets_T2epy
  python_app__backend__app__api__main_T2epy --> python_app__backend__app__api__routes__agents_T2epy
  python_app__backend__app__api__main_T2epy --> python_app__backend__app__api__routes__tickets_T2epy
  python_app__backend__app__api__routes__agents_T2epy --> python_app__backend__app__crud_T2epy
  python_app__backend__app__api__routes__agents_T2epy --> python_app__backend__app__models_T2epy
  python_app__backend__app__api__routes__tickets_T2epy --> python_app__backend__app__crud_T2epy
  python_app__backend__app__api__routes__tickets_T2epy --> python_app__backend__app__models_T2epy
  python_app__backend__app__api__routes__tickets_T2epy --> python_app__backend__app__core
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [FastAPI router `backend/app/api/routes/agents.py`](routes/agents~2epy.md) · No description yet. · uses 2, used by 1
- [FastAPI router `backend/app/api/routes/tickets.py`](routes/tickets~2epy.md) · Opens, reads and closes the tickets. · uses 3, used by 2
