---
type: Part
title: "Rails app ."
description: "The trip planner: maps, stops and plans of a trip."
x-ikarita-format: "1"
---

[Map](../README.md) › Rails app `.`

# Rails app `.`

- Kind: Rails app
- Output: website
- Code: [`config/application.rb`](../../../config/application.rb)
- Tags: `rails`, `stimulus-rails`
- Module: `TripPlanner`

## What it does

> The trip planner: maps, stops and plans of a trip.

## Entry points and pages

None.

## Uses

- [AI service `OpenAI`](../outside-service/service-openai.md) · exact · 2 relations of parts inside · [`package.json:10`](../../../package.json#L10)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot("Rails app . · website"):::this
  outside_service__service_openai[/"AI service OpenAI"/]
  ruby_app___Aroot --> outside_service__service_openai
  classDef this stroke-width:3px
```

## Inside

This part has 3 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  outside_service__service_openai[/"AI service OpenAI"/]:::outside
  subgraph ruby_app___Aroot ["Rails app . · website"]
    ruby_app___Aroot__config["settings config"]
    ruby_app___Aroot__trip_T2dplanner_T2dagent["Node.js program trip-planner-agent"]
    ruby_app___Aroot__app["folder app"]
  end
  ruby_app___Aroot__trip_T2dplanner_T2dagent --> outside_service__service_openai
  ruby_app___Aroot__app -.-> ruby_app___Aroot__trip_T2dplanner_T2dagent
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [settings `config`](@root/config.md) · Settings: files `2 .rb`. · uses 0, used by 0
- [folder `app`](@root/app.md) · No description yet. · uses 1, used by 0

### Row 2

- [Node.js program `trip-planner-agent`](@root/trip~2dplanner~2dagent.md) · The planning assistant that runs beside the Rails app. · uses 1, used by 1
