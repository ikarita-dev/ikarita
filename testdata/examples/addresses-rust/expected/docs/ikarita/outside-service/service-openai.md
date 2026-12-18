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
- Code: [`src/ai.rs:4`](../../../src/ai.rs#L4)

## Used for

`reach ›`

- [module `reach::ai`](../crate/reach/ai.md): No description in the code. Address `api.openai.com`.

## What it does

- Host: `api.openai.com`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.
- Whether the code calls this address in production. The map found the address as a text in the code.

## Uses

None.

## Used by

- [crate `reach`](../crate/reach.md) · approximate · 1 relation of a part inside · [`src/ai.rs:4`](../../../src/ai.rs#L4)

## Neighbours

```mermaid
flowchart TB
  crate__reach("crate reach · binary")
  outside_service__service_openai[/"AI service OpenAI"/]:::this
  crate__reach -.-> outside_service__service_openai
  classDef this stroke-width:3px
```
