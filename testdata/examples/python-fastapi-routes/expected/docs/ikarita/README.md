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
- calls over the network with no fixed address or path in the code
- cron jobs of the server: no file of the repository declares them
- entry points of frameworks with no pattern
- functions and classes that a signal, a plugin or a name in a string gives
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- routes that a package adds
  - [`booking/main.py:20`](../../booking/main.py#L20)
- routes whose path is not a fixed text
  - [`booking/routers/drafts.py:4`](../../booking/routers/drafts.py#L4)
  - [`booking/routers/reports.py:6`](../../booking/routers/reports.py#L6)
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tables that only a job or a command uses
- tests, examples, benchmarks and build scripts
- the path of a request, and the tables of a database, outside the FastAPI app
- the program that starts a FastAPI app: no file of the repository names it
  - [`booking/main.py:12`](../../booking/main.py#L12)

## Descriptions

6 of 21 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [JavaScript program `static`](js-app/static.md) · [`static/app.js`](../../static/app.js)
- [JavaScript file `static/app.js`](js-app/static/app~2ejs.md) · [`static/app.js`](../../static/app.js)
- [folder `booking`](python-app/@root/booking.md) · [`booking/__init__.py`](../../booking/__init__.py)
- [folder `booking/routers`](python-app/@root/booking/routers.md) · [`booking/routers/__init__.py`](../../booking/routers/__init__.py)
- [folder `report`](python-app/@root/report.md) · [`report/app.py`](../../report/app.py)
- [folder `report/pages`](python-app/@root/report/pages.md) · [`report/pages/1_Rooms.py`](../../report/pages/1_Rooms.py)

## The top of the repository

The top of the repository has 2 parts and 0 relations.

```mermaid
flowchart TB
  js_app__static("JavaScript program static")
  python_app___Aroot("FastAPI app booking · website")
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [JavaScript program `static`](js-app/static.md) · No description yet. · uses 0, used by 0
- [FastAPI app `booking`](python-app/@root.md) · website · Books rooms and desks. · uses 0, used by 0
