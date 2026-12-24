---
type: Part
title: "Qdrant database Qdrant"
description: "Qdrant database."
x-ikarita-format: "1"
---

[Map](../README.md) › Qdrant database `Qdrant`

# Qdrant database `Qdrant`

- Kind: Qdrant database
- Code: [`pyproject.toml:9`](../../../pyproject.toml#L9)

## Used for

`reading-agent › tools ›`

- [Python file `tools/search.py`](../python-app/@root/tools/search~2epy.md): Finds the pages that are near a question. Package `qdrant-client`.

## What it does

- Package: `qdrant-client in pyproject.toml`

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [MCP server `reading-agent`](../python-app/@root.md) · exact · package `qdrant-client`, and 1 relation of a part inside · [`pyproject.toml:9`](../../../pyproject.toml#L9)

## Neighbours

```mermaid
flowchart TB
  data_store__database_qdrant[("Qdrant database Qdrant")]:::this
  python_app___Aroot("MCP server reading-agent · binary")
  python_app___Aroot --> data_store__database_qdrant
  classDef this stroke-width:3px
```
