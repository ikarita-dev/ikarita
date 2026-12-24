---
type: Part
title: "Flask app library"
description: "Lends books to the readers of a town."
x-ikarita-format: "1"
---

[Map](../README.md) › Flask app `library`

# Flask app `library`

- Kind: Flask app
- Output: website
- Code: [`pyproject.toml`](../../../pyproject.toml)
- Tags: `flask`

## What it does

The `description` in `pyproject.toml`: Lends books to the readers of a town.

The doc comment:

> Makes the app and registers its blueprints.

## Entry points and pages

- REST `DELETE /api/readers/…` · [Flask blueprint `library/api/readers.py`](@root/library/api/readers~2epy.md) · [`library/api/readers.py:23`](../../../library/api/readers.py#L23)
- REST `DELETE /books/<int:book_id>` · [Flask blueprint `library/books.py`](@root/library/books~2epy.md) · [`library/books.py:15`](../../../library/books.py#L15)
- REST `GET /` · [Flask blueprint `library/pages.py`](@root/library/pages~2epy.md) · [`library/pages.py:9`](../../../library/pages.py#L9)
- REST `GET /api/readers/<int:reader_id>` · [Flask blueprint `library/api/readers.py`](@root/library/api/readers~2epy.md) · [`library/api/readers.py:18`](../../../library/api/readers.py#L18)
- REST `GET /books/<int:book_id>` · [Flask blueprint `library/books.py`](@root/library/books~2epy.md) · [`library/books.py:12`](../../../library/books.py#L12)
- REST `GET /books/new` · [Flask blueprint `library/books.py`](@root/library/books~2epy.md) · [`library/books.py:29`](../../../library/books.py#L29)
- REST `GET /contact` · [Flask blueprint `library/pages.py`](@root/library/pages~2epy.md) · [`library/pages.py:14`](../../../library/pages.py#L14)
- REST `GET /health` · [Python file `library/__init__.py`](@root/library/__init__~2epy.md) · [`library/__init__.py:19`](../../../library/__init__.py#L19)
- REST `GET /index` · [Flask blueprint `library/pages.py`](@root/library/pages~2epy.md) · [`library/pages.py:9`](../../../library/pages.py#L9)
- REST `GET /search` · [Python file `library/search.py`](@root/library/search~2epy.md) · [`library/search.py:6`](../../../library/search.py#L6)
- REST `POST /books/<int:book_id>/lend` · [Flask blueprint `library/books.py`](@root/library/books~2epy.md) · [`library/books.py:19`](../../../library/books.py#L19)
- REST `POST /contact` · [Flask blueprint `library/pages.py`](@root/library/pages~2epy.md) · [`library/pages.py:14`](../../../library/pages.py#L14)
- Page `contact.html` · [Flask blueprint `library/pages.py`](@root/library/pages~2epy.md) · [`library/templates/contact.html`](../../../library/templates/contact.html)
- Page `index.html` · [Flask blueprint `library/pages.py`](@root/library/pages~2epy.md) · [`library/templates/index.html`](../../../library/templates/index.html)

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 1 part inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph python_app___Aroot ["Flask app library · website"]
    python_app___Aroot__library["folder library"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `library`](@root/library.md) · Makes the app and registers its blueprints. · uses 0, used by 0
