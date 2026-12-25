---
type: Part
title: "Node.js program trip-planner-agent"
description: "The planning assistant that runs beside the Rails app."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Rails app `.`](../@root.md) › Node.js program `trip-planner-agent`

# Node.js program `trip-planner-agent`

- Kind: Node.js program
- Code: [`package.json`](../../../../package.json)

## What it does

The `description` in `package.json`: The planning assistant that runs beside the Rails app.

## Entry points and pages

None.

## Uses

- [AI service `OpenAI`](../../outside-service/service-openai.md) · exact · package `@ai-sdk/openai`, and 1 relation of a part inside · [`package.json:10`](../../../../package.json#L10)

## Used by

- [folder `app`](app.md) · approximate · 1 relation of a part inside · [`app/services/planner_client.rb:3`](../../../../app/services/planner_client.rb#L3)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__trip_T2dplanner_T2dagent["Node.js program trip-planner-agent"]:::this
  ruby_app___Aroot__app["folder app"]
  outside_service__service_openai[/"AI service OpenAI"/]:::outside
  ruby_app___Aroot__trip_T2dplanner_T2dagent --> outside_service__service_openai
  ruby_app___Aroot__app -.-> ruby_app___Aroot__trip_T2dplanner_T2dagent
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  outside_service__service_openai[/"AI service OpenAI"/]:::outside
  subgraph ruby_app___Aroot__trip_T2dplanner_T2dagent ["Node.js program trip-planner-agent"]
    ruby_app___Aroot__trip_T2dplanner_T2dagent__config["settings config"]
    ruby_app___Aroot__trip_T2dplanner_T2dagent__agent["folder agent"]
  end
  ruby_app___Aroot__trip_T2dplanner_T2dagent__agent --> outside_service__service_openai
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [settings `config`](trip~2dplanner~2dagent/config.md) · Settings: files `2 .rb`. · uses 0, used by 0
- [folder `agent`](trip~2dplanner~2dagent/agent.md) · No description yet. · uses 1, used by 0
