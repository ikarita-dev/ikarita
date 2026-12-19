---
type: Part
title: "JavaScript file agent/server.js"
description: "Answers the questions of a traveller about a trip."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [Node.js program `trip-planner-agent`](../../trip~2dplanner~2dagent.md) › [folder `agent`](../agent.md) › JavaScript file `agent/server.js`

# JavaScript file `agent/server.js`

- Kind: JavaScript file
- Code: [`agent/server.js`](../../../../../../agent/server.js)

## What it does

> Answers the questions of a traveller about a trip.

## Entry points and pages

None.

## Uses

- [AI service `OpenAI`](../../../../outside-service/service-openai.md) · exact · package `@ai-sdk/openai` · [`agent/server.js:2`](../../../../../../agent/server.js#L2)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__trip_T2dplanner_T2dagent__agent__server_T2ejs["JavaScript file server.js"]:::this
  outside_service__service_openai[/"AI service OpenAI"/]:::outside
  ruby_app___Aroot__trip_T2dplanner_T2dagent__agent__server_T2ejs --> outside_service__service_openai
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
