---
type: Part
title: "AI service Anthropic"
description: "AI service."
x-ikarita-format: "1"
---

[Map](../README.md) › AI service `Anthropic`

# AI service `Anthropic`

- Kind: AI service
- Role: outside service
- Code: [`package.json:10`](../../../package.json#L10)

## Used for

`. › app › javascript › controllers ›`

- [JavaScript file `app/javascript/controllers/summary_controller.js`](../ruby-app/@root/app/javascript/controllers/summary_controller~2ejs.md): Writes a short summary of a call. Package `@ai-sdk/anthropic`.

## What it does

- Package: `@ai-sdk/anthropic ^2.0.0 in package.json`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [Rails app `.`](../ruby-app/@root.md) · exact · package `@ai-sdk/anthropic`, and 1 relation of a part inside · [`package.json:10`](../../../package.json#L10)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot("Rails app . · website")
  outside_service__service_anthropic[/"AI service Anthropic"/]:::this
  ruby_app___Aroot --> outside_service__service_anthropic
  classDef this stroke-width:3px
```
