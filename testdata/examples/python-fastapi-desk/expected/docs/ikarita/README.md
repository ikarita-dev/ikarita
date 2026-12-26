---
type: Map
title: "Map of this repository"
description: "The map of the architecture of this repository, made from its code by ikarita."
x-ikarita-format: "1"
x-ikarita-version: "0.0.0"
---

# Map of this repository

ikarita writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `ikarita map`. Each part has a page. This page shows the parts at the top of the repository.

## What the map did not look for

- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- cron jobs of the server: no file of the repository declares them
- entry points of frameworks with no pattern
- functions and classes that a signal, a plugin or a name in a string gives
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

11 of 17 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [TypeScript file `frontend/src/tickets.ts`](js-app/frontend/src/tickets~2ets.md) · [`frontend/src/tickets.ts`](../../frontend/src/tickets.ts)
- [folder `frontend/src`](js-app/frontend/src.md) · [`frontend/src/main.tsx`](../../frontend/src/main.tsx)
- [FastAPI app `backend`](python-app/backend.md) · [`backend/pyproject.toml`](../../backend/pyproject.toml)
- [FastAPI router `backend/app/api/main.py`](python-app/backend/app/api/main~2epy.md) · [`backend/app/api/main.py`](../../backend/app/api/main.py)
- [FastAPI router `backend/app/api/routes/agents.py`](python-app/backend/app/api/routes/agents~2epy.md) · [`backend/app/api/routes/agents.py`](../../backend/app/api/routes/agents.py)
- [Python file `backend/app/core/db.py`](python-app/backend/app/core/db~2epy.md) · [`backend/app/core/db.py`](../../backend/app/core/db.py)
- [Python file `backend/app/crud.py`](python-app/backend/app/crud~2epy.md) · [`backend/app/crud.py`](../../backend/app/crud.py)
- [folder `backend/app`](python-app/backend/app.md) · [`backend/app/__init__.py`](../../backend/app/__init__.py)
- [folder `backend/app/api`](python-app/backend/app/api.md) · [`backend/app/api/__init__.py`](../../backend/app/api/__init__.py)
- [folder `backend/app/api/routes`](python-app/backend/app/api/routes.md) · [`backend/app/api/routes/__init__.py`](../../backend/app/api/routes/__init__.py)
- [folder `backend/app/core`](python-app/backend/app/core.md) · [`backend/app/core/config.py`](../../backend/app/core/config.py)

## The top of the repository

The top of the repository has 3 parts and 2 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  js_app__frontend("Vite website frontend")
  python_app__backend("FastAPI app backend · website")
  js_app__frontend -.-> python_app__backend
  python_app__backend --> data_store__database_postgresql
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Vite website `frontend`](js-app/frontend.md) · Starts the pages of the desk. · uses 1, used by 0

### Row 2

- [FastAPI app `backend`](python-app/backend.md) · website · No description yet. · uses 1, used by 1

### Row 3

- [PostgreSQL database `PostgreSQL`](data-store/database-postgresql.md) · PostgreSQL database. · uses 0, used by 1
