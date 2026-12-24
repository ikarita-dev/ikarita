---
type: Part
title: "AI service Hugging Face"
description: "AI service."
x-ikarita-format: "1"
---

[Map](../README.md) › AI service `Hugging Face`

# AI service `Hugging Face`

- Kind: AI service
- Role: outside service
- Code: [`agent/embed.py:5`](../../../agent/embed.py#L5)

## Used for

`reading-agent › agent ›`

- [Python file `agent/embed.py`](../python-app/@root/agent/embed~2epy.md): Turns a page into numbers. Package `transformers`.

## What it does

- Package: `transformers in pyproject.toml`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [MCP server `reading-agent`](../python-app/@root.md) · exact · 1 relation of a part inside · [`agent/embed.py:5`](../../../agent/embed.py#L5)

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot("MCP server reading-agent · binary")
  outside_service__service_hugging_face[/"AI service Hugging Face"/]:::this
  python_app___Aroot --> outside_service__service_hugging_face
  classDef this stroke-width:3px
```
