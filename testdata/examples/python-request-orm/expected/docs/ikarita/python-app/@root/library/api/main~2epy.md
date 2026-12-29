---
type: Part
title: "FastAPI router library/api/main.py"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [FastAPI app `library`](../../../@root.md) › [folder `library`](../../library.md) › [folder `library/api`](../api.md) › FastAPI router `library/api/main.py`

# FastAPI router `library/api/main.py`

- Kind: FastAPI router
- Code: [`library/api/main.py`](../../../../../../library/api/main.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [FastAPI router `library/notices.py`](../notices~2epy.md) · exact · import · [`library/api/main.py:3`](../../../../../../library/api/main.py#L3)

## Used by

- [Python file `library/main.py`](../main~2epy.md) · exact · import · [`library/main.py:5`](../../../../../../library/main.py#L5)

## Addresses to check

- `/notices/{member}`, `/notices/{member}/clean`

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__library__api__main_T2epy["FastAPI router main.py"]:::this
  python_app___Aroot__library__main_T2epy["Python file main.py"]:::outside
  python_app___Aroot__library__notices_T2epy["FastAPI router notices.py"]:::outside
  python_app___Aroot__library__api__main_T2epy --> python_app___Aroot__library__notices_T2epy
  python_app___Aroot__library__main_T2epy --> python_app___Aroot__library__api__main_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
