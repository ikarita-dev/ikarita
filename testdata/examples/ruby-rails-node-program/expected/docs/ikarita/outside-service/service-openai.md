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
- Code: [`package.json:10`](../../../package.json#L10)

## Used for

`trip-planner-agent › agent ›`

- [JavaScript file `agent/server.js`](../js-app/@root/agent/server~2ejs.md): Answers the questions of a traveller about a trip. Package `@ai-sdk/openai`.

## What it does

- Package: `@ai-sdk/openai 4.0.0 in package.json`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [Node.js program `trip-planner-agent`](../js-app/@root.md) · exact · package `@ai-sdk/openai`, and 1 relation of a part inside · [`package.json:10`](../../../package.json#L10)

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot("Node.js program trip-planner-agent")
  outside_service__service_openai[/"AI service OpenAI"/]:::this
  js_app___Aroot --> outside_service__service_openai
  classDef this stroke-width:3px
```
