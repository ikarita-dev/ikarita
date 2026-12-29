---
type: Part
title: "folder library/api"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [FastAPI app `library`](../../@root.md) › [folder `library`](../library.md) › folder `library/api`

# folder `library/api`

- Kind: folder
- Code: [`library/api/__init__.py`](../../../../../library/api/__init__.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [FastAPI router `library/notices.py`](notices~2epy.md) · exact · 1 relation of a part inside · [`library/api/main.py:3`](../../../../../library/api/main.py#L3)

Indirect: 4 more parts, through the parts above.

## Used by

- [Python file `library/main.py`](main~2epy.md) · exact · 1 relation of a part inside · [`library/main.py:5`](../../../../../library/main.py#L5)

## Addresses to check

- `main.py`: `/notices/{member}`, `/notices/{member}/clean`

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__library__main_T2epy["Python file main.py"]
  python_app___Aroot__library__notices_T2epy["FastAPI router notices.py"]
  python_app___Aroot__library__api["folder api"]:::this
  python_app___Aroot__library__main_T2epy --> python_app___Aroot__library__api
  python_app___Aroot__library__api --> python_app___Aroot__library__notices_T2epy
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  python_app___Aroot__library__main_T2epy["Python file main.py"]:::outside
  python_app___Aroot__library__notices_T2epy["FastAPI router notices.py"]:::outside
  subgraph python_app___Aroot__library__api ["folder api"]
    python_app___Aroot__library__api__main_T2epy["FastAPI router main.py"]
  end
  python_app___Aroot__library__api__main_T2epy --> python_app___Aroot__library__notices_T2epy
  python_app___Aroot__library__main_T2epy --> python_app___Aroot__library__api__main_T2epy
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [FastAPI router `library/api/main.py`](api/main~2epy.md) · No description yet. · uses 1, used by 1
