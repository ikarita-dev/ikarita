---
type: Part
title: "PostgreSQL database PostgreSQL"
description: "PostgreSQL database."
x-ikarita-format: "1"
---

[Map](../README.md) › PostgreSQL database `PostgreSQL`

# PostgreSQL database `PostgreSQL`

- Kind: PostgreSQL database
- Code: [`pyproject.toml:7`](../../../pyproject.toml#L7)

## Used for

`shop › customers ›`

- [Django models `customers/models.py`](../python-app/@root/customers/models~2epy.md): No description yet. Package `django`.

`shop › orders ›`

- [Django models `orders/models.py`](../python-app/@root/orders/models~2epy.md): The orders of a seller, with their lines. Package `django`.

## What it does

- Package: `django in pyproject.toml`
- Package: `psycopg >=3.3 in pyproject.toml`
- engine set in: [`config/settings/base.py:25`](../../../config/settings/base.py#L25)

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [Django project `shop`](../python-app/@root.md) · exact · package `psycopg`, and 2 relations of parts inside · [`pyproject.toml:7`](../../../pyproject.toml#L7)

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::this
  python_app___Aroot("Django project shop · website")
  python_app___Aroot --> data_store__database_postgresql
  classDef this stroke-width:3px
```
