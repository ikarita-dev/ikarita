---
type: Part
title: "Flask blueprint library/api/__init__.py"
description: "The API for the terminals of the library."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Flask app `library`](../../../@root.md) › [folder `library`](../../library.md) › [folder `library/api`](../api.md) › Flask blueprint `library/api/__init__.py`

# Flask blueprint `library/api/__init__.py`

- Kind: Flask blueprint
- Code: [`library/api/__init__.py`](../../../../../../library/api/__init__.py)

## What it does

> The API for the terminals of the library.

## Entry points and pages

None.

## Uses

- [Flask blueprint `library/api/readers.py`](readers~2epy.md) · exact · import · [`library/api/__init__.py:4`](../../../../../../library/api/__init__.py#L4)

## Used by

- [Python file `library/__init__.py`](../__init__~2epy.md) · exact · import · [`library/__init__.py:9`](../../../../../../library/__init__.py#L9)

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__library___U_Uinit_U_U_T2epy["Python file __init__.py"]:::outside
  python_app___Aroot__library__api___U_Uinit_U_U_T2epy["Flask blueprint __init__.py"]:::this
  python_app___Aroot__library__api__readers_T2epy["Flask blueprint readers.py"]
  python_app___Aroot__library___U_Uinit_U_U_T2epy --> python_app___Aroot__library__api___U_Uinit_U_U_T2epy
  python_app___Aroot__library__api___U_Uinit_U_U_T2epy --> python_app___Aroot__library__api__readers_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
