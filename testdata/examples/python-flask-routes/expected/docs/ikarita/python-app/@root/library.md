---
type: Part
title: "folder library"
description: "Makes the app and registers its blueprints."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Flask app `library`](../@root.md) › folder `library`

# folder `library`

- Kind: folder
- Code: [`library/__init__.py`](../../../../library/__init__.py)

## What it does

> Makes the app and registers its blueprints.

## Entry points and pages

- REST `DELETE /api/readers/…` · [Flask blueprint `library/api/readers.py`](library/api/readers~2epy.md) · [`library/api/readers.py:23`](../../../../library/api/readers.py#L23)
- REST `DELETE /books/<int:book_id>` · [Flask blueprint `library/books.py`](library/books~2epy.md) · [`library/books.py:15`](../../../../library/books.py#L15)
- REST `GET /` · [Flask blueprint `library/pages.py`](library/pages~2epy.md) · [`library/pages.py:9`](../../../../library/pages.py#L9)
- REST `GET /api/readers/<int:reader_id>` · [Flask blueprint `library/api/readers.py`](library/api/readers~2epy.md) · [`library/api/readers.py:18`](../../../../library/api/readers.py#L18)
- REST `GET /books/<int:book_id>` · [Flask blueprint `library/books.py`](library/books~2epy.md) · [`library/books.py:12`](../../../../library/books.py#L12)
- REST `GET /books/new` · [Flask blueprint `library/books.py`](library/books~2epy.md) · [`library/books.py:29`](../../../../library/books.py#L29)
- REST `GET /contact` · [Flask blueprint `library/pages.py`](library/pages~2epy.md) · [`library/pages.py:14`](../../../../library/pages.py#L14)
- REST `GET /health` · [Python file `library/__init__.py`](library/__init__~2epy.md) · [`library/__init__.py:19`](../../../../library/__init__.py#L19)
- REST `GET /index` · [Flask blueprint `library/pages.py`](library/pages~2epy.md) · [`library/pages.py:9`](../../../../library/pages.py#L9)
- REST `GET /search` · [Python file `library/search.py`](library/search~2epy.md) · [`library/search.py:6`](../../../../library/search.py#L6)
- REST `POST /books/<int:book_id>/lend` · [Flask blueprint `library/books.py`](library/books~2epy.md) · [`library/books.py:19`](../../../../library/books.py#L19)
- REST `POST /contact` · [Flask blueprint `library/pages.py`](library/pages~2epy.md) · [`library/pages.py:14`](../../../../library/pages.py#L14)
- Page `contact.html` · [Flask blueprint `library/pages.py`](library/pages~2epy.md) · [`library/templates/contact.html`](../../../../library/templates/contact.html)
- Page `index.html` · [Flask blueprint `library/pages.py`](library/pages~2epy.md) · [`library/templates/index.html`](../../../../library/templates/index.html)

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 6 parts inside, 0 related parts outside and 5 relations.

```mermaid
flowchart TB
  subgraph python_app___Aroot__library ["folder library"]
    python_app___Aroot__library___U_Uinit_U_U_T2epy["Python file __init__.py"]
    python_app___Aroot__library__books_T2epy["Flask blueprint books.py"]
    python_app___Aroot__library__guard_T2epy["Python file guard.py"]
    python_app___Aroot__library__pages_T2epy["Flask blueprint pages.py"]
    python_app___Aroot__library__search_T2epy["Python file search.py"]
    python_app___Aroot__library__api["folder api"]
  end
  python_app___Aroot__library___U_Uinit_U_U_T2epy --> python_app___Aroot__library__books_T2epy
  python_app___Aroot__library___U_Uinit_U_U_T2epy --> python_app___Aroot__library__pages_T2epy
  python_app___Aroot__library___U_Uinit_U_U_T2epy --> python_app___Aroot__library__search_T2epy
  python_app___Aroot__library___U_Uinit_U_U_T2epy --> python_app___Aroot__library__api
  python_app___Aroot__library__books_T2epy --> python_app___Aroot__library__guard_T2epy
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `library/__init__.py`](library/__init__~2epy.md) · Makes the app and registers its blueprints. · uses 4, used by 0

### Row 2

- [Flask blueprint `library/books.py`](library/books~2epy.md) · Lists, changes and lends the books. · uses 1, used by 1
- [Python file `library/guard.py`](library/guard~2epy.md) · Sends a person with no session to the login page. · uses 0, used by 1
- [Flask blueprint `library/pages.py`](library/pages~2epy.md) · Shows the first pages of the site. · uses 0, used by 1
- [Python file `library/search.py`](library/search~2epy.md) · Finds books by their words. · uses 0, used by 1
- [folder `library/api`](library/api.md) · The API for the terminals of the library. · uses 0, used by 1
