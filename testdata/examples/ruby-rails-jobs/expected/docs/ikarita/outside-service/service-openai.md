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
- Code: [`app/services/care_advisor.rb:3`](../../../app/services/care_advisor.rb#L3)

## Used for

`. › app › services ›`

- [Ruby file `app/services/care_advisor.rb`](../ruby-app/@root/app/services/care_advisor~2erb.md): Asks an AI model how to care for a plant. Address `api.openai.com`.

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

- [Rails app `.`](../ruby-app/@root.md) · approximate · 1 relation of a part inside · [`app/services/care_advisor.rb:3`](../../../app/services/care_advisor.rb#L3)

Indirect: 3 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot("Rails app . · website")
  outside_service__service_openai[/"AI service OpenAI"/]:::this
  ruby_app___Aroot -.-> outside_service__service_openai
  classDef this stroke-width:3px
```
