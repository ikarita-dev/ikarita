---
type: Part
title: "Node.js program trip-planner-agent"
description: "The planning assistant that runs beside the Rails app."
x-ikarita-format: "1"
---

[Map](../README.md) › Node.js program `trip-planner-agent`

# Node.js program `trip-planner-agent`

- Kind: Node.js program
- Code: [`package.json`](../../../package.json)

## What it does

The `description` in `package.json`: The planning assistant that runs beside the Rails app.

## Entry points and pages

None.

## Uses

- [AI service `OpenAI`](../outside-service/service-openai.md) · exact · package `@ai-sdk/openai`, and 1 relation of a part inside · [`package.json:10`](../../../package.json#L10)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot("Node.js program trip-planner-agent"):::this
  outside_service__service_openai[/"AI service OpenAI"/]
  js_app___Aroot --> outside_service__service_openai
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  outside_service__service_openai[/"AI service OpenAI"/]:::outside
  subgraph js_app___Aroot ["Node.js program trip-planner-agent"]
    js_app___Aroot__agent["folder agent"]
  end
  js_app___Aroot__agent --> outside_service__service_openai
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `agent`](@root/agent.md) · No description in the code. · uses 1, used by 0
