---
type: Part
title: "FastAPI router reports/sales.py"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [FastAPI app `reports`](../reports.md) › FastAPI router `reports/sales.py`

# FastAPI router `reports/sales.py`

- Kind: FastAPI router
- Code: [`reports/sales.py`](../../../../reports/sales.py)

## What it does

No description yet.

## Entry points and pages

- REST `GET /…/sales/{year}` · [`reports/sales.py:9`](../../../../reports/sales.py#L9)

## Uses

- [database models `reports/tables.py`](tables~2epy.md) · exact · import · [`reports/sales.py:3`](../../../../reports/sales.py#L3)

Indirect: 1 more part, through the parts above.

## Used by

- [Python file `reports/main.py`](main~2epy.md) · exact · import · [`reports/main.py:6`](../../../../reports/main.py#L6)

## Neighbours

```mermaid
flowchart TB
  python_app__reports__main_T2epy["Python file main.py"]
  python_app__reports__sales_T2epy["FastAPI router sales.py"]:::this
  python_app__reports__tables_T2epy["database models tables.py"]
  python_app__reports__main_T2epy --> python_app__reports__sales_T2epy
  python_app__reports__sales_T2epy --> python_app__reports__tables_T2epy
  classDef this stroke-width:3px
```
