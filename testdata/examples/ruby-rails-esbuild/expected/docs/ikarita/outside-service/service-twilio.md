---
type: Part
title: "SMS service Twilio"
description: "SMS service."
x-ikarita-format: "1"
---

[Map](../README.md) › SMS service `Twilio`

# SMS service `Twilio`

- Kind: SMS service
- Role: outside service
- Code: [`package.json:11`](../../../package.json#L11)

## Used for

`. › app › javascript › controllers ›`

- [JavaScript file `app/javascript/controllers/phone_controller.js`](../ruby-app/@root/app/javascript/controllers/phone_controller~2ejs.md): Calls a customer from the browser. Package `@twilio/voice-sdk`.

## What it does

- Package: `@twilio/voice-sdk ^2.12.2 in package.json`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [Rails app `.`](../ruby-app/@root.md) · exact · package `@twilio/voice-sdk`, and 1 relation of a part inside · [`package.json:11`](../../../package.json#L11)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot("Rails app . · website")
  outside_service__service_twilio[/"SMS service Twilio"/]:::this
  ruby_app___Aroot --> outside_service__service_twilio
  classDef this stroke-width:3px
```
