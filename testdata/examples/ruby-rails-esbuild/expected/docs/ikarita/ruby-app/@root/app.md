---
type: Part
title: "folder app"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Rails app `.`](../@root.md) › folder `app`

# folder `app`

- Kind: folder
- Code: [`app/controllers/application_controller.rb`](../../../../app/controllers/application_controller.rb)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [AI service `Anthropic`](../../outside-service/service-anthropic.md) · exact · 1 relation of a part inside · [`app/javascript/controllers/summary_controller.js:3`](../../../../app/javascript/controllers/summary_controller.js#L3)
- [SMS service `Twilio`](../../outside-service/service-twilio.md) · exact · 2 relations of parts inside · [`app/javascript/controllers/phone_controller.js:3`](../../../../app/javascript/controllers/phone_controller.js#L3)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app["folder app"]:::this
  outside_service__service_anthropic[/"AI service Anthropic"/]:::outside
  outside_service__service_twilio[/"SMS service Twilio"/]:::outside
  ruby_app___Aroot__app --> outside_service__service_anthropic
  ruby_app___Aroot__app --> outside_service__service_twilio
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 4 parts inside, 2 related parts outside and 4 relations.

```mermaid
flowchart TB
  outside_service__service_anthropic[/"AI service Anthropic"/]:::outside
  outside_service__service_twilio[/"SMS service Twilio"/]:::outside
  subgraph ruby_app___Aroot__app ["folder app"]
    ruby_app___Aroot__app__javascript["browser code javascript"]
    ruby_app___Aroot__app__views["Rails views views"]
    ruby_app___Aroot__app__controllers["Rails controllers controllers"]
    ruby_app___Aroot__app__models["Rails models models"]
  end
  ruby_app___Aroot__app__javascript --> outside_service__service_anthropic
  ruby_app___Aroot__app__javascript --> outside_service__service_twilio
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__models --> outside_service__service_twilio
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [browser code `app/javascript`](app/javascript.md) · No description in the code. · uses 2, used by 0
- [Rails views `app/views`](app/views.md) · No description in the code. · uses 0, used by 0
- [Rails controllers `app/controllers`](app/controllers.md) · No description in the code. · uses 1, used by 0

### Row 2

- [Rails models `app/models`](app/models.md) · No description in the code. · uses 1, used by 1
