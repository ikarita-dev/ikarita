---
type: Part
title: "Python file tools/search.py"
description: "Finds the pages that are near a question."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [MCP server `reading-agent`](../../@root.md) › [folder `tools`](../tools.md) › Python file `tools/search.py`

# Python file `tools/search.py`

- Kind: Python file
- Code: [`tools/search.py`](../../../../../tools/search.py)

## What it does

> Finds the pages that are near a question.

## Entry points and pages

None.

## Uses

- [Qdrant database `Qdrant`](../../../data-store/database-qdrant.md) · exact · package `qdrant-client` · [`tools/search.py:3`](../../../../../tools/search.py#L3)
- [folder `agent`](../agent.md) · exact · 1 relation of a part inside · [`tools/search.py:5`](../../../../../tools/search.py#L5)

## Used by

- [Python file `server.py`](../server~2epy.md) · exact · import · [`server.py:6`](../../../../../server.py#L6)

## Neighbours

```mermaid
flowchart TB
  data_store__database_qdrant[("Qdrant database Qdrant")]:::outside
  python_app___Aroot__server_T2epy["Python file server.py"]:::outside
  python_app___Aroot__tools__search_T2epy["Python file search.py"]:::this
  python_app___Aroot__agent["folder agent"]:::outside
  python_app___Aroot__server_T2epy --> python_app___Aroot__tools__search_T2epy
  python_app___Aroot__tools__search_T2epy --> data_store__database_qdrant
  python_app___Aroot__tools__search_T2epy --> python_app___Aroot__agent
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
