---
type: Part
title: "folder tools"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [MCP server `reading-agent`](../@root.md) › folder `tools`

# folder `tools`

- Kind: folder
- Code: [`tools/search.py`](../../../../tools/search.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [Qdrant database `Qdrant`](../../data-store/database-qdrant.md) · exact · 1 relation of a part inside · [`tools/search.py:3`](../../../../tools/search.py#L3)
- [folder `agent`](agent.md) · exact · 1 relation of a part inside · [`tools/search.py:5`](../../../../tools/search.py#L5)

Indirect: 4 more parts, through the parts above.

## Used by

- [Python file `server.py`](server~2epy.md) · exact · 1 relation of a part inside · [`server.py:6`](../../../../server.py#L6)

## Neighbours

```mermaid
flowchart TB
  data_store__database_qdrant[("Qdrant database Qdrant")]:::outside
  python_app___Aroot__server_T2epy["Python file server.py"]
  python_app___Aroot__agent["folder agent"]
  python_app___Aroot__tools["folder tools"]:::this
  python_app___Aroot__server_T2epy --> python_app___Aroot__tools
  python_app___Aroot__tools --> data_store__database_qdrant
  python_app___Aroot__tools --> python_app___Aroot__agent
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 3 related parts outside and 3 relations.

```mermaid
flowchart TB
  data_store__database_qdrant[("Qdrant database Qdrant")]:::outside
  python_app___Aroot__server_T2epy["Python file server.py"]:::outside
  python_app___Aroot__agent["folder agent"]:::outside
  subgraph python_app___Aroot__tools ["folder tools"]
    python_app___Aroot__tools__search_T2epy["Python file search.py"]
  end
  python_app___Aroot__server_T2epy --> python_app___Aroot__tools__search_T2epy
  python_app___Aroot__tools__search_T2epy --> data_store__database_qdrant
  python_app___Aroot__tools__search_T2epy --> python_app___Aroot__agent
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `tools/search.py`](tools/search~2epy.md) · Finds the pages that are near a question. · uses 2, used by 1
