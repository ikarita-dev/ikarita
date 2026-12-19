---
type: Part
title: "folder agent"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Node.js program `trip-planner-agent`](../@root.md) › folder `agent`

# folder `agent`

- Kind: folder
- Code: [`agent/server.js`](../../../../agent/server.js)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [AI service `OpenAI`](../../outside-service/service-openai.md) · exact · 1 relation of a part inside · [`agent/server.js:2`](../../../../agent/server.js#L2)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__agent["folder agent"]:::this
  outside_service__service_openai[/"AI service OpenAI"/]:::outside
  js_app___Aroot__agent --> outside_service__service_openai
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  outside_service__service_openai[/"AI service OpenAI"/]:::outside
  subgraph js_app___Aroot__agent ["folder agent"]
    js_app___Aroot__agent__server_T2ejs["JavaScript file server.js"]
  end
  js_app___Aroot__agent__server_T2ejs --> outside_service__service_openai
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [JavaScript file `agent/server.js`](agent/server~2ejs.md) · Answers the questions of a traveller about a trip. · uses 1, used by 0
