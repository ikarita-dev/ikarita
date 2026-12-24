---
type: Part
title: "Flask blueprint library/books.py"
description: "Lists, changes and lends the books."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Flask app `library`](../../@root.md) › [folder `library`](../library.md) › Flask blueprint `library/books.py`

# Flask blueprint `library/books.py`

- Kind: Flask blueprint
- Code: [`library/books.py`](../../../../../library/books.py)

## What it does

> Lists, changes and lends the books.

## Entry points and pages

- REST `DELETE /books/<int:book_id>` · [`library/books.py:15`](../../../../../library/books.py#L15)
- REST `GET /books/<int:book_id>` · [`library/books.py:12`](../../../../../library/books.py#L12)
- REST `GET /books/new` · [`library/books.py:29`](../../../../../library/books.py#L29)
- REST `POST /books/<int:book_id>/lend` · [`library/books.py:19`](../../../../../library/books.py#L19)

## Uses

- [Python file `library/guard.py`](guard~2epy.md) · exact · import · [`library/books.py:5`](../../../../../library/books.py#L5)

## Used by

- [Python file `library/__init__.py`](__init__~2epy.md) · exact · import · [`library/__init__.py:10`](../../../../../library/__init__.py#L10)

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__library___U_Uinit_U_U_T2epy["Python file __init__.py"]
  python_app___Aroot__library__books_T2epy["Flask blueprint books.py"]:::this
  python_app___Aroot__library__guard_T2epy["Python file guard.py"]
  python_app___Aroot__library___U_Uinit_U_U_T2epy --> python_app___Aroot__library__books_T2epy
  python_app___Aroot__library__books_T2epy --> python_app___Aroot__library__guard_T2epy
  classDef this stroke-width:3px
```
