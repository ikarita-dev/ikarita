---
type: Part
title: "Rails models app/models"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `.`](../../@root.md) › [folder `app`](../app.md) › Rails models `app/models`

# Rails models `app/models`

- Kind: Rails models
- Code: [`app/models/application_record.rb`](../../../../../app/models/application_record.rb)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [SMS service `Twilio`](../../../outside-service/service-twilio.md) · exact · 1 relation of a part inside · [`app/models/call.rb:3`](../../../../../app/models/call.rb#L3)

## Used by

- [Rails controllers `app/controllers`](controllers.md) · approximate · 1 relation of a part inside · [`app/controllers/calls_controller.rb:3`](../../../../../app/controllers/calls_controller.rb#L3)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]
  ruby_app___Aroot__app__models["Rails models models"]:::this
  outside_service__service_twilio[/"SMS service Twilio"/]:::outside
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__models --> outside_service__service_twilio
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  outside_service__service_twilio[/"SMS service Twilio"/]:::outside
  subgraph ruby_app___Aroot__app__models ["Rails models models"]
    ruby_app___Aroot__app__models__application_Urecord_T2erb["Ruby file application_record.rb"]
    ruby_app___Aroot__app__models__call_T2erb["Ruby file call.rb"]
  end
  ruby_app___Aroot__app__models__call_T2erb --> outside_service__service_twilio
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models__call_T2erb
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `app/models/application_record.rb`](models/application_record~2erb.md) · No description in the code. · uses 0, used by 0
- [Ruby file `app/models/call.rb`](models/call~2erb.md) · One phone call with a customer. · uses 1, used by 1
