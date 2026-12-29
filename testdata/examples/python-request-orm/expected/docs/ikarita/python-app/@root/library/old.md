---
type: Part
title: "folder library/old"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [FastAPI app `library`](../../@root.md) › [folder `library`](../library.md) › folder `library/old`

# folder `library/old`

- Kind: folder
- Code: [`library/old/__init__.py`](../../../../../library/old/__init__.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [SQLite database `SQLite`](../../../data-store/database-sqlite.md) · exact · 1 relation of a part inside · [`library/old/models.py:1`](../../../../../library/old/models.py#L1)
- [database models `library/base.py`](base~2epy.md) · exact · 1 relation of a part inside · [`library/old/models.py:3`](../../../../../library/old/models.py#L3)

## Used by

- [FastAPI router `library/routes.py`](routes~2epy.md) · exact · 1 relation of a part inside · [`library/routes.py:11`](../../../../../library/routes.py#L11)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  python_app___Aroot__library__base_T2epy["database models base.py"]
  python_app___Aroot__library__routes_T2epy["FastAPI router routes.py"]
  python_app___Aroot__library__old["folder old"]:::this
  python_app___Aroot__library__routes_T2epy --> python_app___Aroot__library__old
  python_app___Aroot__library__old --> data_store__database_sqlite
  python_app___Aroot__library__old --> python_app___Aroot__library__base_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 3 related parts outside and 3 relations.

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  python_app___Aroot__library__base_T2epy["database models base.py"]:::outside
  python_app___Aroot__library__routes_T2epy["FastAPI router routes.py"]:::outside
  subgraph python_app___Aroot__library__old ["folder old"]
    python_app___Aroot__library__old__models_T2epy["database models models.py"]
  end
  python_app___Aroot__library__old__models_T2epy --> data_store__database_sqlite
  python_app___Aroot__library__old__models_T2epy --> python_app___Aroot__library__base_T2epy
  python_app___Aroot__library__routes_T2epy --> python_app___Aroot__library__old__models_T2epy
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [database models `library/old/models.py`](old/models~2epy.md) · The members of the paper cards: the same class name, another table. · uses 2, used by 1
