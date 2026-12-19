---
type: Part
title: "Ruby file app/models/call.rb"
description: "One phone call with a customer."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails models `app/models`](../models.md) › Ruby file `app/models/call.rb`

# Ruby file `app/models/call.rb`

- Kind: Ruby file
- Code: [`app/models/call.rb`](../../../../../../app/models/call.rb)
- Base class: `ApplicationRecord`

## What it does

> One phone call with a customer.

## Entry points and pages

None.

## Uses

- [SMS service `Twilio`](../../../../outside-service/service-twilio.md) · exact · package `twilio-ruby` · [`app/models/call.rb:3`](../../../../../../app/models/call.rb#L3)

## Used by

- [Rails controllers `app/controllers`](../controllers.md) · approximate · 1 relation of a part inside · [`app/controllers/calls_controller.rb:3`](../../../../../../app/controllers/calls_controller.rb#L3)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__models__call_T2erb["Ruby file call.rb"]:::this
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  outside_service__service_twilio[/"SMS service Twilio"/]:::outside
  ruby_app___Aroot__app__models__call_T2erb --> outside_service__service_twilio
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models__call_T2erb
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
