---
type: Part
title: "Python file server.py"
description: "The tools that a model can call."
x-ikarita-format: "1"
---

[Map](../../README.md) › [MCP server `reading-agent`](../@root.md) › Python file `server.py`

# Python file `server.py`

- Kind: Python file
- Code: [`server.py`](../../../../server.py)

## What it does

> The tools that a model can call.

## Entry points and pages

- MCP `tool ask` · [`server.py:12`](../../../../server.py#L12)

## Uses

- [folder `agent`](agent.md) · exact · 1 relation of a part inside · [`server.py:5`](../../../../server.py#L5)
- [folder `tools`](tools.md) · exact · 1 relation of a part inside · [`server.py:6`](../../../../server.py#L6)

Indirect: 5 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__server_T2epy["Python file server.py"]:::this
  python_app___Aroot__agent["folder agent"]
  python_app___Aroot__tools["folder tools"]
  python_app___Aroot__server_T2epy --> python_app___Aroot__agent
  python_app___Aroot__server_T2epy --> python_app___Aroot__tools
  classDef this stroke-width:3px
```
