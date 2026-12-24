---
type: Part
title: "Python file library/__init__.py"
description: "Makes the app and registers its blueprints."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Flask app `library`](../../@root.md) › [folder `library`](../library.md) › Python file `library/__init__.py`

# Python file `library/__init__.py`

- Kind: Python file
- Code: [`library/__init__.py`](../../../../../library/__init__.py)

## What it does

> Makes the app and registers its blueprints.

## Entry points and pages

- REST `GET /health` · [`library/__init__.py:19`](../../../../../library/__init__.py#L19)

## Uses

- [Flask blueprint `library/books.py`](books~2epy.md) · exact · import · [`library/__init__.py:10`](../../../../../library/__init__.py#L10)
- [Flask blueprint `library/pages.py`](pages~2epy.md) · exact · import · [`library/__init__.py:11`](../../../../../library/__init__.py#L11)
- [Python file `library/search.py`](search~2epy.md) · exact · import · [`library/__init__.py:8`](../../../../../library/__init__.py#L8)
- [folder `library/api`](api.md) · exact · 1 relation of a part inside · [`library/__init__.py:9`](../../../../../library/__init__.py#L9)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__library___U_Uinit_U_U_T2epy["Python file __init__.py"]:::this
  python_app___Aroot__library__books_T2epy["Flask blueprint books.py"]
  python_app___Aroot__library__pages_T2epy["Flask blueprint pages.py"]
  python_app___Aroot__library__search_T2epy["Python file search.py"]
  python_app___Aroot__library__api["folder api"]
  python_app___Aroot__library___U_Uinit_U_U_T2epy --> python_app___Aroot__library__books_T2epy
  python_app___Aroot__library___U_Uinit_U_U_T2epy --> python_app___Aroot__library__pages_T2epy
  python_app___Aroot__library___U_Uinit_U_U_T2epy --> python_app___Aroot__library__search_T2epy
  python_app___Aroot__library___U_Uinit_U_U_T2epy --> python_app___Aroot__library__api
  classDef this stroke-width:3px
```
