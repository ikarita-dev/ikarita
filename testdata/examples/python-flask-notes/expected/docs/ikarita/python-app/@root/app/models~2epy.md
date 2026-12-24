---
type: Part
title: "database models app/models.py"
description: "One note of a person."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Flask app `.`](../../@root.md) › [folder `app`](../app.md) › database models `app/models.py`

# database models `app/models.py`

- Kind: database models
- Code: [`app/models.py`](../../../../../app/models.py)

## What it does

> One note of a person.

## Entry points and pages

None.

## Uses

- [Python file `app/__init__.py`](__init__~2epy.md) · exact · import · [`app/models.py:1`](../../../../../app/models.py#L1)

Indirect: 3 more parts, through the parts above.

## Used by

- [Python file `notes.py`](../notes~2epy.md) · exact · import · [`notes.py:2`](../../../../../notes.py#L2)
- [folder `app/main`](main.md) · exact · 1 relation of a part inside · [`app/main/routes.py:5`](../../../../../app/main/routes.py#L5)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__app___U_Uinit_U_U_T2epy["Python file __init__.py"]
  python_app___Aroot__app__models_T2epy["database models models.py"]:::this
  python_app___Aroot__notes_T2epy["Python file notes.py"]:::outside
  python_app___Aroot__app__main["folder main"]
  python_app___Aroot__app__models_T2epy --> python_app___Aroot__app___U_Uinit_U_U_T2epy
  python_app___Aroot__notes_T2epy --> python_app___Aroot__app__models_T2epy
  python_app___Aroot__app__main --> python_app___Aroot__app__models_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
