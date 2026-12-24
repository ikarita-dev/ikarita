---
type: Part
title: "Python file tide/server.py"
description: "Starts the MCP server and gives it its tools."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [MCP server `tide`](../../@root.md) › [folder `tide`](../tide.md) › Python file `tide/server.py`

# Python file `tide/server.py`

- Kind: Python file
- Code: [`tide/server.py`](../../../../../tide/server.py)

## What it does

> Starts the MCP server and gives it its tools.

## Entry points and pages

- MCP `tool compare-days` · [`tide/server.py:19`](../../../../../tide/server.py#L19)
- MCP `tool tide_at` · [`tide/server.py:13`](../../../../../tide/server.py#L13)
- MCP `tool …` · [`tide/server.py:25`](../../../../../tide/server.py#L25)
- CLI `tide` · [`tide/server.py:40`](../../../../../tide/server.py#L40)

## Uses

- [Python file `tide/harbours.py`](harbours~2epy.md) · exact · import · [`tide/server.py:4`](../../../../../tide/server.py#L4)
- [Python file `tide/moon.py`](moon~2epy.md) · exact · import · [`tide/server.py:4`](../../../../../tide/server.py#L4)
- [Python file `tide/next.py`](next~2epy.md) · exact · import · [`tide/server.py:5`](../../../../../tide/server.py#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__tide__harbours_T2epy["Python file harbours.py"]
  python_app___Aroot__tide__moon_T2epy["Python file moon.py"]
  python_app___Aroot__tide__next_T2epy["Python file next.py"]
  python_app___Aroot__tide__server_T2epy["Python file server.py"]:::this
  python_app___Aroot__tide__server_T2epy --> python_app___Aroot__tide__harbours_T2epy
  python_app___Aroot__tide__server_T2epy --> python_app___Aroot__tide__moon_T2epy
  python_app___Aroot__tide__server_T2epy --> python_app___Aroot__tide__next_T2epy
  classDef this stroke-width:3px
```
