---
type: Part
title: "Python file app/main/routes.py"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Flask app `.`](../../../@root.md) › [folder `app`](../../app.md) › [folder `app/main`](../main.md) › Python file `app/main/routes.py`

# Python file `app/main/routes.py`

- Kind: Python file
- Code: [`app/main/routes.py`](../../../../../../app/main/routes.py)

## What it does

No description yet.

## Entry points and pages

- REST `GET /` · [`app/main/routes.py:9`](../../../../../../app/main/routes.py#L9)
- Page `index.html` · [`app/templates/index.html`](../../../../../../app/templates/index.html)

## Uses

- [Python file `app/__init__.py`](../__init__~2epy.md) · exact · import · [`app/main/routes.py:3`](../../../../../../app/main/routes.py#L3)
- [Flask blueprint `app/main/__init__.py`](__init__~2epy.md) · exact · import · [`app/main/routes.py:4`](../../../../../../app/main/routes.py#L4)
- [database models `app/models.py`](../models~2epy.md) · exact · import · [`app/main/routes.py:5`](../../../../../../app/main/routes.py#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__app___U_Uinit_U_U_T2epy["Python file __init__.py"]:::outside
  python_app___Aroot__app__main___U_Uinit_U_U_T2epy["Flask blueprint __init__.py"]
  python_app___Aroot__app__main__routes_T2epy["Python file routes.py"]:::this
  python_app___Aroot__app__models_T2epy["database models models.py"]:::outside
  python_app___Aroot__app__main__routes_T2epy --> python_app___Aroot__app___U_Uinit_U_U_T2epy
  python_app___Aroot__app__main__routes_T2epy --> python_app___Aroot__app__main___U_Uinit_U_U_T2epy
  python_app___Aroot__app__main__routes_T2epy --> python_app___Aroot__app__models_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
