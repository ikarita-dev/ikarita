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
- Code: [`requirements.txt:2`](../../../requirements.txt#L2)

## Used for

`. ›`

- [notebook `02_ask_a_model.ipynb`](../python-app/@root/02_ask_a_model~2eipynb.md): Ask a model Package `openai`.

## What it does

- Package: `openai in requirements.txt`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [Python notebooks `.`](../python-app/@root.md) · exact · package `openai`, and 1 relation of a part inside · [`requirements.txt:2`](../../../requirements.txt#L2)

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot("Python notebooks . · binary")
  outside_service__service_openai[/"AI service OpenAI"/]:::this
  python_app___Aroot --> outside_service__service_openai
  classDef this stroke-width:3px
```
