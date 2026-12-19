---
type: Part
title: "JavaScript file app/javascript/controllers/phone_controller.js"
description: "Calls a customer from the browser."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Rails app `.`](../../../../@root.md) › [folder `app`](../../../app.md) › [browser code `app/javascript`](../../javascript.md) › [folder `app/javascript/controllers`](../controllers.md) › JavaScript file `app/javascript/controllers/phone_controller.js`

# JavaScript file `app/javascript/controllers/phone_controller.js`

- Kind: JavaScript file
- Code: [`app/javascript/controllers/phone_controller.js`](../../../../../../../app/javascript/controllers/phone_controller.js)

## What it does

> Calls a customer from the browser.

## Entry points and pages

None.

## Uses

- [SMS service `Twilio`](../../../../../outside-service/service-twilio.md) · exact · package `@twilio/voice-sdk` · [`app/javascript/controllers/phone_controller.js:3`](../../../../../../../app/javascript/controllers/phone_controller.js#L3)

## Used by

- [JavaScript file `app/javascript/application.js`](../application~2ejs.md) · exact · import · [`app/javascript/application.js:2`](../../../../../../../app/javascript/application.js#L2)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__javascript__application_T2ejs["JavaScript file application.js"]:::outside
  ruby_app___Aroot__app__javascript__controllers__phone_Ucontroller_T2ejs["JavaScript file phone_controller.js"]:::this
  outside_service__service_twilio[/"SMS service Twilio"/]:::outside
  ruby_app___Aroot__app__javascript__application_T2ejs --> ruby_app___Aroot__app__javascript__controllers__phone_Ucontroller_T2ejs
  ruby_app___Aroot__app__javascript__controllers__phone_Ucontroller_T2ejs --> outside_service__service_twilio
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
