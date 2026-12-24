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
- Code: [`pyproject.toml:4`](../../../pyproject.toml#L4)

## Used for

`herbarium › herbarium ›`

- [Python file `herbarium/stories.py`](../python-app/@root/herbarium/stories~2epy.md): Writes the story of a plant with a prompt from the folder prompts. Package `openai`.

## What it does

- Package: `openai >=2.1 in pyproject.toml`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [FastAPI app `herbarium`](../python-app/@root.md) · exact · package `openai`, and 1 relation of a part inside · [`pyproject.toml:4`](../../../pyproject.toml#L4)

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot("FastAPI app herbarium · website")
  outside_service__service_openai[/"AI service OpenAI"/]:::this
  python_app___Aroot --> outside_service__service_openai
  classDef this stroke-width:3px
```
