---
type: Part
title: "Python file app/__init__.py"
description: "A small app for notes."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Flask app `.`](../../@root.md) › [folder `app`](../app.md) › Python file `app/__init__.py`

# Python file `app/__init__.py`

- Kind: Python file
- Code: [`app/__init__.py`](../../../../../app/__init__.py)

## What it does

> A small app for notes.
>
> Use it with::
>
>     app = Flask(__name__)

## Entry points and pages

None.

## Uses

- [SQLite database `SQLite`](../../../data-store/database-sqlite.md) · exact · package `flask-sqlalchemy` · [`app/__init__.py:9`](../../../../../app/__init__.py#L9)
- [Python file `config.py`](../config~2epy.md) · exact · import · [`app/__init__.py:11`](../../../../../app/__init__.py#L11)
- [folder `app/main`](main.md) · exact · 1 relation of a part inside · [`app/__init__.py:20`](../../../../../app/__init__.py#L20)

Indirect: 1 more part, through the parts above.

## Used by

- [database models `app/models.py`](models~2epy.md) · exact · import · [`app/models.py:1`](../../../../../app/models.py#L1)
- [Python file `notes.py`](../notes~2epy.md) · exact · import · [`notes.py:1`](../../../../../notes.py#L1)
- [folder `app/main`](main.md) · exact · 1 relation of a part inside · [`app/main/routes.py:3`](../../../../../app/main/routes.py#L3)

## Neighbours

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  python_app___Aroot__app___U_Uinit_U_U_T2epy["Python file __init__.py"]:::this
  python_app___Aroot__app__models_T2epy["database models models.py"]
  python_app___Aroot__config_T2epy["Python file config.py"]:::outside
  python_app___Aroot__notes_T2epy["Python file notes.py"]:::outside
  python_app___Aroot__app__main["folder main"]
  python_app___Aroot__app___U_Uinit_U_U_T2epy --> data_store__database_sqlite
  python_app___Aroot__app___U_Uinit_U_U_T2epy --> python_app___Aroot__config_T2epy
  python_app___Aroot__app___U_Uinit_U_U_T2epy --> python_app___Aroot__app__main
  python_app___Aroot__app__models_T2epy --> python_app___Aroot__app___U_Uinit_U_U_T2epy
  python_app___Aroot__notes_T2epy --> python_app___Aroot__app___U_Uinit_U_U_T2epy
  python_app___Aroot__app__main --> python_app___Aroot__app___U_Uinit_U_U_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
