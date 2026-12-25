---
type: Part
title: "SQLite database SQLite"
description: "SQLite database."
x-ikarita-format: "1"
---

[Map](../README.md) › SQLite database `SQLite`

# SQLite database `SQLite`

- Kind: SQLite database
- Code: [`requirements.txt:2`](../../../requirements.txt#L2)

## Used for

`. › app ›`

- [Python file `app/__init__.py`](../python-app/@root/app/__init__~2epy.md): A small app for notes. Package `flask-sqlalchemy`.

## What it does

- Package: `flask-sqlalchemy ==3.1.1 in requirements.txt`
- engine by default (the environment can change it): [`config.py:7`](../../../config.py#L7)

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [Flask app `.`](../python-app/@root.md) · exact · package `flask-sqlalchemy`, and 1 relation of a part inside · [`requirements.txt:2`](../../../requirements.txt#L2)

## Neighbours

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::this
  python_app___Aroot("Flask app . · website")
  python_app___Aroot --> data_store__database_sqlite
  classDef this stroke-width:3px
```
