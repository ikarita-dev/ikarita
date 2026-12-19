---
type: Part
title: "browser code app/javascript"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `.`](../../@root.md) › [folder `app`](../app.md) › browser code `app/javascript`

# browser code `app/javascript`

- Kind: browser code
- Code: [`app/javascript/application.js`](../../../../../app/javascript/application.js)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [AI service `Anthropic`](../../../outside-service/service-anthropic.md) · exact · 1 relation of a part inside · [`app/javascript/controllers/summary_controller.js:3`](../../../../../app/javascript/controllers/summary_controller.js#L3)
- [SMS service `Twilio`](../../../outside-service/service-twilio.md) · exact · 1 relation of a part inside · [`app/javascript/controllers/phone_controller.js:3`](../../../../../app/javascript/controllers/phone_controller.js#L3)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__javascript["browser code javascript"]:::this
  outside_service__service_anthropic[/"AI service Anthropic"/]:::outside
  outside_service__service_twilio[/"SMS service Twilio"/]:::outside
  ruby_app___Aroot__app__javascript --> outside_service__service_anthropic
  ruby_app___Aroot__app__javascript --> outside_service__service_twilio
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 2 related parts outside and 3 relations.

```mermaid
flowchart TB
  outside_service__service_anthropic[/"AI service Anthropic"/]:::outside
  outside_service__service_twilio[/"SMS service Twilio"/]:::outside
  subgraph ruby_app___Aroot__app__javascript ["browser code javascript"]
    ruby_app___Aroot__app__javascript__application_T2ejs["JavaScript file application.js"]
    ruby_app___Aroot__app__javascript__controllers["folder controllers"]
  end
  ruby_app___Aroot__app__javascript__application_T2ejs --> ruby_app___Aroot__app__javascript__controllers
  ruby_app___Aroot__app__javascript__controllers --> outside_service__service_anthropic
  ruby_app___Aroot__app__javascript__controllers --> outside_service__service_twilio
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [JavaScript file `app/javascript/application.js`](javascript/application~2ejs.md) · The entry of the browser code: it starts the controllers. · uses 1, used by 0

### Row 2

- [folder `app/javascript/controllers`](javascript/controllers.md) · No description in the code. · uses 2, used by 1
