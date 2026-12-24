---
type: Part
title: "folder tide"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [MCP server `tide`](../@root.md) › folder `tide`

# folder `tide`

- Kind: folder
- Code: [`tide/__init__.py`](../../../../tide/__init__.py)

## What it does

No description yet.

## Entry points and pages

- MCP `tool compare-days` · [Python file `tide/server.py`](tide/server~2epy.md) · [`tide/server.py:19`](../../../../tide/server.py#L19)
- MCP `tool find_harbour` · [Python file `tide/harbours.py`](tide/harbours~2epy.md) · [`tide/harbours.py:7`](../../../../tide/harbours.py#L7)
- MCP `tool next_high_water` · [Python file `tide/next.py`](tide/next~2epy.md) · [`tide/next.py:4`](../../../../tide/next.py#L4)
- MCP `tool tide_at` · [Python file `tide/server.py`](tide/server~2epy.md) · [`tide/server.py:13`](../../../../tide/server.py#L13)
- MCP `tool …` · [Python file `tide/server.py`](tide/server~2epy.md) · [`tide/server.py:25`](../../../../tide/server.py#L25)
- CLI `tide` · [Python file `tide/server.py`](tide/server~2epy.md) · [`tide/server.py:40`](../../../../tide/server.py#L40)

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 4 parts inside, 0 related parts outside and 3 relations.

```mermaid
flowchart TB
  subgraph python_app___Aroot__tide ["folder tide"]
    python_app___Aroot__tide__harbours_T2epy["Python file harbours.py"]
    python_app___Aroot__tide__moon_T2epy["Python file moon.py"]
    python_app___Aroot__tide__next_T2epy["Python file next.py"]
    python_app___Aroot__tide__server_T2epy["Python file server.py"]
  end
  python_app___Aroot__tide__server_T2epy --> python_app___Aroot__tide__harbours_T2epy
  python_app___Aroot__tide__server_T2epy --> python_app___Aroot__tide__moon_T2epy
  python_app___Aroot__tide__server_T2epy --> python_app___Aroot__tide__next_T2epy
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `tide/server.py`](tide/server~2epy.md) · Starts the MCP server and gives it its tools. · uses 3, used by 0

### Row 2

- [Python file `tide/harbours.py`](tide/harbours~2epy.md) · Knows the harbours. · uses 0, used by 1
- [Python file `tide/moon.py`](tide/moon~2epy.md) · Knows the moon. · uses 0, used by 1
- [Python file `tide/next.py`](tide/next~2epy.md) · Finds the next high water. · uses 0, used by 1
