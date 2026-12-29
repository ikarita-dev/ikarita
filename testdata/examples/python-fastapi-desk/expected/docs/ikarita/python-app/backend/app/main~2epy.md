---
type: Part
title: "Python file backend/app/main.py"
description: "The API of the help desk."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [FastAPI app `backend`](../../backend.md) › [folder `backend/app`](../app.md) › Python file `backend/app/main.py`

# Python file `backend/app/main.py`

- Kind: Python file
- Code: [`backend/app/main.py`](../../../../../backend/app/main.py)

## What it does

> The API of the help desk.

## Entry points and pages

None.

## Uses

- [folder `backend/app/api`](api.md) · exact · 1 relation of a part inside · [`backend/app/main.py:6`](../../../../../backend/app/main.py#L6)
- [folder `backend/app/core`](core.md) · exact · 1 relation of a part inside · [`backend/app/main.py:7`](../../../../../backend/app/main.py#L7)

Indirect: 3 more parts, through the parts above.

## Used by

None.

## Addresses to check

- `/api/v1/agents/`, `/api/v1/tickets/{ticket_id}`

## Neighbours

```mermaid
flowchart TB
  python_app__backend__app__main_T2epy["Python file main.py"]:::this
  python_app__backend__app__api["folder api"]
  python_app__backend__app__core["folder core"]
  python_app__backend__app__main_T2epy --> python_app__backend__app__api
  python_app__backend__app__main_T2epy --> python_app__backend__app__core
  classDef this stroke-width:3px
```
