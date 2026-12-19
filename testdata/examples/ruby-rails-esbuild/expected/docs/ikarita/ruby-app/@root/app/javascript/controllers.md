---
type: Part
title: "folder app/javascript/controllers"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [browser code `app/javascript`](../javascript.md) › folder `app/javascript/controllers`

# folder `app/javascript/controllers`

- Kind: folder
- Code: [`app/javascript/controllers/phone_controller.js`](../../../../../../app/javascript/controllers/phone_controller.js)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [AI service `Anthropic`](../../../../outside-service/service-anthropic.md) · exact · 1 relation of a part inside · [`app/javascript/controllers/summary_controller.js:3`](../../../../../../app/javascript/controllers/summary_controller.js#L3)
- [SMS service `Twilio`](../../../../outside-service/service-twilio.md) · exact · 1 relation of a part inside · [`app/javascript/controllers/phone_controller.js:3`](../../../../../../app/javascript/controllers/phone_controller.js#L3)

## Used by

- [JavaScript file `app/javascript/application.js`](application~2ejs.md) · exact · 1 relation of a part inside · [`app/javascript/application.js:2`](../../../../../../app/javascript/application.js#L2)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__javascript__application_T2ejs["JavaScript file application.js"]
  ruby_app___Aroot__app__javascript__controllers["folder controllers"]:::this
  outside_service__service_anthropic[/"AI service Anthropic"/]:::outside
  outside_service__service_twilio[/"SMS service Twilio"/]:::outside
  ruby_app___Aroot__app__javascript__application_T2ejs --> ruby_app___Aroot__app__javascript__controllers
  ruby_app___Aroot__app__javascript__controllers --> outside_service__service_anthropic
  ruby_app___Aroot__app__javascript__controllers --> outside_service__service_twilio
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 3 related parts outside and 3 relations.

```mermaid
flowchart TB
  ruby_app___Aroot__app__javascript__application_T2ejs["JavaScript file application.js"]:::outside
  outside_service__service_anthropic[/"AI service Anthropic"/]:::outside
  outside_service__service_twilio[/"SMS service Twilio"/]:::outside
  subgraph ruby_app___Aroot__app__javascript__controllers ["folder controllers"]
    ruby_app___Aroot__app__javascript__controllers__phone_Ucontroller_T2ejs["JavaScript file phone_controller.js"]
    ruby_app___Aroot__app__javascript__controllers__summary_Ucontroller_T2ejs["JavaScript file summary_controller.js"]
  end
  ruby_app___Aroot__app__javascript__application_T2ejs --> ruby_app___Aroot__app__javascript__controllers__phone_Ucontroller_T2ejs
  ruby_app___Aroot__app__javascript__controllers__phone_Ucontroller_T2ejs --> outside_service__service_twilio
  ruby_app___Aroot__app__javascript__controllers__summary_Ucontroller_T2ejs --> outside_service__service_anthropic
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [JavaScript file `app/javascript/controllers/phone_controller.js`](controllers/phone_controller~2ejs.md) · Calls a customer from the browser. · uses 1, used by 1
- [JavaScript file `app/javascript/controllers/summary_controller.js`](controllers/summary_controller~2ejs.md) · Writes a short summary of a call. · uses 1, used by 0
