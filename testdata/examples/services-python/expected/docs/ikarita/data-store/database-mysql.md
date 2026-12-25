---
type: Part
title: "MySQL database MySQL"
description: "MySQL database."
x-ikarita-format: "1"
---

[Map](../README.md) › MySQL database `MySQL`

# MySQL database `MySQL`

- Kind: MySQL database
- Code: [`by-address/requirements.txt:1`](../../../by-address/requirements.txt#L1)

## Used for

- [Python program `no-engine`](../python-app/no~2dengine.md): No description yet. Package `mysqlclient`.

`by-address ›`

- [Python file `by-address/db.py`](../python-app/by~2daddress/db~2epy.md): No description yet. Package `sqlalchemy`.

## What it does

- Package: `mysqlclient in no-engine/requirements.txt`
- Package: `sqlalchemy in by-address/requirements.txt`
- engine set in: [`by-address/db.py:3`](../../../by-address/db.py#L3)

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [Python program `by-address`](../python-app/by~2daddress.md) · exact · package `sqlalchemy`, and 1 relation of a part inside · [`by-address/requirements.txt:1`](../../../by-address/requirements.txt#L1)
- [Python program `no-engine`](../python-app/no~2dengine.md) · exact · package `mysqlclient` · [`no-engine/requirements.txt:3`](../../../no-engine/requirements.txt#L3)

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::this
  python_app__by_T2daddress("Python program by-address")
  python_app__no_T2dengine("Python program no-engine")
  python_app__by_T2daddress --> data_store__database_mysql
  python_app__no_T2dengine --> data_store__database_mysql
  classDef this stroke-width:3px
```
