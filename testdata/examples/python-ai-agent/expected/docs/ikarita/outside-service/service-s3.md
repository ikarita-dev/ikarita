---
type: Part
title: "object storage S3 storage"
description: "Object storage."
x-ikarita-format: "1"
---

[Map](../README.md) › object storage `S3 storage`

# object storage `S3 storage`

- Kind: object storage
- Role: outside service
- Code: [`pyproject.toml:10`](../../../pyproject.toml#L10)

## Used for

`reading-agent › agent ›`

- [Python file `agent/store.py`](../python-app/@root/agent/store~2epy.md): Keeps the scans of the pages. Package `boto3`.

## What it does

- Package: `boto3 in pyproject.toml`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [MCP server `reading-agent`](../python-app/@root.md) · exact · package `boto3`, and 1 relation of a part inside · [`pyproject.toml:10`](../../../pyproject.toml#L10)

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot("MCP server reading-agent · binary")
  outside_service__service_s3[/"object storage S3 storage"/]:::this
  python_app___Aroot --> outside_service__service_s3
  classDef this stroke-width:3px
```
