---
type: Part
title: "Flask blueprint library/api/readers.py"
description: "Answers the questions about one reader."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Flask app `library`](../../../@root.md) › [folder `library`](../../library.md) › [folder `library/api`](../api.md) › Flask blueprint `library/api/readers.py`

# Flask blueprint `library/api/readers.py`

- Kind: Flask blueprint
- Code: [`library/api/readers.py`](../../../../../../library/api/readers.py)

## What it does

> Answers the questions about one reader.

## Entry points and pages

- REST `DELETE /api/readers/…` · [`library/api/readers.py:23`](../../../../../../library/api/readers.py#L23)
- REST `GET /api/readers/<int:reader_id>` · [`library/api/readers.py:18`](../../../../../../library/api/readers.py#L18)

## Uses

None.

## Used by

- [Flask blueprint `library/api/__init__.py`](__init__~2epy.md) · exact · import · [`library/api/__init__.py:4`](../../../../../../library/api/__init__.py#L4)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__library__api___U_Uinit_U_U_T2epy["Flask blueprint __init__.py"]
  python_app___Aroot__library__api__readers_T2epy["Flask blueprint readers.py"]:::this
  python_app___Aroot__library__api___U_Uinit_U_U_T2epy --> python_app___Aroot__library__api__readers_T2epy
  classDef this stroke-width:3px
```
