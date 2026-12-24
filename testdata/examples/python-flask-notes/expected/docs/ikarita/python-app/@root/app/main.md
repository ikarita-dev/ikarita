---
type: Part
title: "folder app/main"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Flask app `.`](../../@root.md) › [folder `app`](../app.md) › folder `app/main`

# folder `app/main`

- Kind: folder
- Code: [`app/main/__init__.py`](../../../../../app/main/__init__.py)

## What it does

No description yet.

## Entry points and pages

- REST `GET /` · [Python file `app/main/routes.py`](main/routes~2epy.md) · [`app/main/routes.py:9`](../../../../../app/main/routes.py#L9)
- Page `index.html` · [Python file `app/main/routes.py`](main/routes~2epy.md) · [`app/templates/index.html`](../../../../../app/templates/index.html)

## Uses

- [Python file `app/__init__.py`](__init__~2epy.md) · exact · 1 relation of a part inside · [`app/main/routes.py:3`](../../../../../app/main/routes.py#L3)
- [database models `app/models.py`](models~2epy.md) · exact · 1 relation of a part inside · [`app/main/routes.py:5`](../../../../../app/main/routes.py#L5)

Indirect: 2 more parts, through the parts above.

## Used by

- [Python file `app/__init__.py`](__init__~2epy.md) · exact · 1 relation of a part inside · [`app/__init__.py:20`](../../../../../app/__init__.py#L20)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__app___U_Uinit_U_U_T2epy["Python file __init__.py"]
  python_app___Aroot__app__models_T2epy["database models models.py"]
  python_app___Aroot__app__main["folder main"]:::this
  python_app___Aroot__app___U_Uinit_U_U_T2epy --> python_app___Aroot__app__main
  python_app___Aroot__app__main --> python_app___Aroot__app___U_Uinit_U_U_T2epy
  python_app___Aroot__app__main --> python_app___Aroot__app__models_T2epy
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 2 related parts outside and 4 relations.

```mermaid
flowchart TB
  python_app___Aroot__app___U_Uinit_U_U_T2epy["Python file __init__.py"]:::outside
  python_app___Aroot__app__models_T2epy["database models models.py"]:::outside
  subgraph python_app___Aroot__app__main ["folder main"]
    python_app___Aroot__app__main___U_Uinit_U_U_T2epy["Flask blueprint __init__.py"]
    python_app___Aroot__app__main__routes_T2epy["Python file routes.py"]
  end
  python_app___Aroot__app___U_Uinit_U_U_T2epy --> python_app___Aroot__app__main___U_Uinit_U_U_T2epy
  python_app___Aroot__app__main__routes_T2epy --> python_app___Aroot__app___U_Uinit_U_U_T2epy
  python_app___Aroot__app__main__routes_T2epy --> python_app___Aroot__app__main___U_Uinit_U_U_T2epy
  python_app___Aroot__app__main__routes_T2epy --> python_app___Aroot__app__models_T2epy
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `app/main/routes.py`](main/routes~2epy.md) · No description yet. · uses 3, used by 0

### Row 2

- [Flask blueprint `app/main/__init__.py`](main/__init__~2epy.md) · No description yet. · uses 0, used by 2
