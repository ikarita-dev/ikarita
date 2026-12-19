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
- Code: [`package.json:12`](../../../package.json#L12)

## Used for

`. › app › javascript › controllers ›`

- [JavaScript file `app/javascript/controllers/phone_controller.js`](../ruby-app/@root/app/javascript/controllers/phone_controller~2ejs.md): Calls a customer from the browser. Package `@twilio/voice-sdk`.

`. › app › models ›`

- [Ruby file `app/models/call.rb`](../ruby-app/@root/app/models/call~2erb.md): One phone call with a customer. Package `twilio-ruby`.

## What it does

- Package: `@twilio/voice-sdk ^2.12.2 in package.json`
- Package: `twilio-ruby ~> 7.9 in Gemfile`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [Rails app `.`](../ruby-app/@root.md) · exact · package `twilio-ruby`, package `@twilio/voice-sdk`, and 2 relations of parts inside · [`Gemfile:7`](../../../Gemfile#L7)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot("Rails app . · website")
  outside_service__service_twilio[/"SMS service Twilio"/]:::this
  ruby_app___Aroot --> outside_service__service_twilio
  classDef this stroke-width:3px
```
