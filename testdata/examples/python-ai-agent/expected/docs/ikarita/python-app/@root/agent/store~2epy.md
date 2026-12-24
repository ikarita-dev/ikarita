---
type: Part
title: "Python file agent/store.py"
description: "Keeps the scans of the pages."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [MCP server `reading-agent`](../../@root.md) › [folder `agent`](../agent.md) › Python file `agent/store.py`

# Python file `agent/store.py`

- Kind: Python file
- Code: [`agent/store.py`](../../../../../agent/store.py)

## What it does

> Keeps the scans of the pages.

## Entry points and pages

None.

## Uses

- [object storage `S3 storage`](../../../outside-service/service-s3.md) · exact · package `boto3` · [`agent/store.py:5`](../../../../../agent/store.py#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__agent__store_T2epy["Python file store.py"]:::this
  outside_service__service_s3[/"object storage S3 storage"/]:::outside
  python_app___Aroot__agent__store_T2epy --> outside_service__service_s3
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
