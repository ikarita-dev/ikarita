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
- commands of argparse
  - [`parcel/report/__main__.py:7`](../../parcel/report/__main__.py#L7)
- commands with a name that is not a fixed text
  - [`parcel/labels.py:18`](../../parcel/labels.py#L18)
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

5 of 17 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [folder `depot`](python-app/@root/depot.md) · [`depot/__init__.py`](../../depot/__init__.py)
- [folder `depot/management`](python-app/@root/depot/management.md) · [`depot/management/__init__.py`](../../depot/management/__init__.py)
- [Django commands `depot/management/commands`](python-app/@root/depot/management/commands.md) · [`depot/management/commands/__init__.py`](../../depot/management/commands/__init__.py)
- [folder `parcel`](python-app/@root/parcel.md) · [`parcel/__init__.py`](../../parcel/__init__.py)
- [folder `parcel/report`](python-app/@root/parcel/report.md) · [`parcel/report/__init__.py`](../../parcel/report/__init__.py)

## The top of the repository

The top of the repository has 1 part and 0 relations.

```mermaid
flowchart TB
  python_app___Aroot("Flask app parcel · binary, website")
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Flask app `parcel`](python-app/@root.md) · binary, website · Sends parcels and follows them from a terminal. · uses 0, used by 0
