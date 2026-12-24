---
type: Part
title: "AI service OpenAI"
description: "AI service."
x-ikarita-format: "1"
---

[Map](../README.md) › AI service `OpenAI`

# AI service `OpenAI`

- Kind: AI service
- Role: outside service
- Code: [`pyproject.toml:7`](../../../pyproject.toml#L7)

## Used for

`reading-agent › agent ›`

- [Python file `agent/answer.py`](../python-app/@root/agent/answer~2epy.md): Writes the answer with the pages that the search found. Package `langchain-openai`.

## What it does

- Package: `langchain-openai in pyproject.toml`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [MCP server `reading-agent`](../python-app/@root.md) · exact · package `langchain-openai`, and 1 relation of a part inside · [`pyproject.toml:7`](../../../pyproject.toml#L7)

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot("MCP server reading-agent · binary")
  outside_service__service_openai[/"AI service OpenAI"/]:::this
  python_app___Aroot --> outside_service__service_openai
  classDef this stroke-width:3px
```
