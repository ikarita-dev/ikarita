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
- database packages that do not name their engine
  - [`boats/models.py:2`](../../boats/models.py#L2)
- entry points of frameworks with no pattern
- functions and classes that a signal, a plugin or a name in a string gives
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- routes whose controller is not on the map
  - [`boats/urls.py:9`](../../boats/urls.py#L9)
- routes whose path is not a fixed text
  - [`ferry/urls.py:20`](../../ferry/urls.py#L20)
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tables that only a job or a command uses
- tests, examples, benchmarks and build scripts
- views with a name that is not a fixed text
  - [`tickets/views.py:21`](../../tickets/views.py#L21)

## Descriptions

3 of 13 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Django app `boats`](python-app/@root/boats.md) · [`boats/__init__.py`](../../boats/__init__.py)
- [folder `ferry`](python-app/@root/ferry.md) · [`ferry/__init__.py`](../../ferry/__init__.py)
- [Django app `tickets`](python-app/@root/tickets.md) · [`tickets/__init__.py`](../../tickets/__init__.py)

## The top of the repository

The top of the repository has 1 part and 0 relations.

```mermaid
flowchart TB
  python_app___Aroot("Django project ferry · website")
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Django project `ferry`](python-app/@root.md) · website · Sells tickets for three ferries. · uses 0, used by 0
