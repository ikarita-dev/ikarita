---
type: Part
title: "module reach::ai"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `reach`](../reach.md) › module `reach::ai`

# module `reach::ai`

- Kind: module
- Code: [`src/ai.rs`](../../../../src/ai.rs)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [AI service `OpenAI`](../../outside-service/service-openai.md) · approximate · address `api.openai.com` · [`src/ai.rs:4`](../../../../src/ai.rs#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__reach__ai["module ai"]:::this
  outside_service__service_openai[/"AI service OpenAI"/]:::outside
  crate__reach__ai -.-> outside_service__service_openai
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
