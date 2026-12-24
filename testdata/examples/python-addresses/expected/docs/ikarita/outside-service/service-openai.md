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
- Code: [`web/pyproject.toml:4`](../../../web/pyproject.toml#L4)

## Used for

`postcards › postcards ›`

- [Python file `web/postcards/pictures.py`](../python-app/web/postcards/pictures~2epy.md): Asks a model of another company to crop a picture. Package `openai`.

## What it does

- Package: `openai >=2.1 in web/pyproject.toml`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [FastAPI app `web`](../python-app/web.md) · exact · package `openai`, and 1 relation of a part inside · [`web/pyproject.toml:4`](../../../web/pyproject.toml#L4)

## Neighbours

```mermaid
flowchart TB
  python_app__web("FastAPI app web · website")
  outside_service__service_openai[/"AI service OpenAI"/]:::this
  python_app__web --> outside_service__service_openai
  classDef this stroke-width:3px
```
