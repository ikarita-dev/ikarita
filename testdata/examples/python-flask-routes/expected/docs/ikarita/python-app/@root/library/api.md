---
type: Part
title: "folder library/api"
description: "The API for the terminals of the library."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Flask app `library`](../../@root.md) › [folder `library`](../library.md) › folder `library/api`

# folder `library/api`

- Kind: folder
- Code: [`library/api/__init__.py`](../../../../../library/api/__init__.py)

## What it does

> The API for the terminals of the library.

## Entry points and pages

- REST `DELETE /api/readers/…` · [Flask blueprint `library/api/readers.py`](api/readers~2epy.md) · [`library/api/readers.py:23`](../../../../../library/api/readers.py#L23)
- REST `GET /api/readers/<int:reader_id>` · [Flask blueprint `library/api/readers.py`](api/readers~2epy.md) · [`library/api/readers.py:18`](../../../../../library/api/readers.py#L18)

## Uses

None.

## Used by

- [Python file `library/__init__.py`](__init__~2epy.md) · exact · 1 relation of a part inside · [`library/__init__.py:9`](../../../../../library/__init__.py#L9)

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__library___U_Uinit_U_U_T2epy["Python file __init__.py"]
  python_app___Aroot__library__api["folder api"]:::this
  python_app___Aroot__library___U_Uinit_U_U_T2epy --> python_app___Aroot__library__api
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  python_app___Aroot__library___U_Uinit_U_U_T2epy["Python file __init__.py"]:::outside
  subgraph python_app___Aroot__library__api ["folder api"]
    python_app___Aroot__library__api___U_Uinit_U_U_T2epy["Flask blueprint __init__.py"]
    python_app___Aroot__library__api__readers_T2epy["Flask blueprint readers.py"]
  end
  python_app___Aroot__library___U_Uinit_U_U_T2epy --> python_app___Aroot__library__api___U_Uinit_U_U_T2epy
  python_app___Aroot__library__api___U_Uinit_U_U_T2epy --> python_app___Aroot__library__api__readers_T2epy
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Flask blueprint `library/api/__init__.py`](api/__init__~2epy.md) · The API for the terminals of the library. · uses 1, used by 1

### Row 2

- [Flask blueprint `library/api/readers.py`](api/readers~2epy.md) · Answers the questions about one reader. · uses 0, used by 1
