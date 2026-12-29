---
type: Map
title: "Map of this repository"
description: "The map of the architecture of this repository, made from its code by ikarita."
x-ikarita-format: "1"
x-ikarita-version: "0.0.0"
---

# Map of this repository

ikarita writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `ikarita map`. Each part has a page. This page shows the parts at the top of the repository.

## Addresses to check

A page with the section "Addresses to check" names the addresses that can use its file: check them after a change of it. This list can miss an address. The map does not follow a call through the middleware of an app, a method of an object whose type the code does not say, or a function that a library calls.

## What the map did not look for

- UTCP entry points
- a static folder that a configuration of the framework moves
- calls of a website to a path that no part of the map serves
  - [`frontend/src/cart.ts:4`](../../frontend/src/cart.ts#L4)
- calls over the network with no fixed address or path in the code
- cron jobs of the server: no file of the repository declares them
- entry points of frameworks with no pattern
- functions and classes that a signal, a plugin or a name in a string gives
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tables that only a job or a command uses
- tests, examples, benchmarks and build scripts
- the path of a request, and the tables of a database, outside the FastAPI app
- the program that starts a FastAPI app: no file of the repository names it
  - [`backend/market/main.py:7`](../../backend/market/main.py#L7)

## Descriptions

3 of 12 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [folder `frontend/src`](js-app/frontend/src.md) · [`frontend/src/cart.ts`](../../frontend/src/cart.ts)
- [folder `backend/market`](python-app/backend/market.md) · [`backend/market/__init__.py`](../../backend/market/__init__.py)
- [folder `backend/market/routers`](python-app/backend/market/routers.md) · [`backend/market/routers/__init__.py`](../../backend/market/routers/__init__.py)

## The top of the repository

The top of the repository has 2 parts and 1 relation.

```mermaid
flowchart TB
  js_app__frontend("website frontend")
  python_app__backend("FastAPI app backend · website")
  js_app__frontend -.-> python_app__backend
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [website `frontend`](js-app/frontend.md) · The pages of a market. · uses 1, used by 0

### Row 2

- [FastAPI app `backend`](python-app/backend.md) · website · The API of a market. · uses 0, used by 1
