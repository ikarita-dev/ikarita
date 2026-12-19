---
type: Part
title: "web address hub.sensorly.dev"
description: "Web address."
x-ikarita-format: "1"
---

[Map](../README.md) › web address `hub.sensorly.dev`

# web address `hub.sensorly.dev`

- Kind: web address
- Role: outside service
- Code: [`app/services/sensor_hub.rb:4`](../../../app/services/sensor_hub.rb#L4)

## Used for

`. › app › services ›`

- [Ruby file `app/services/sensor_hub.rb`](../ruby-app/@root/app/services/sensor_hub~2erb.md): Lists the sensors of the hub. Address `hub.sensorly.dev`.

## What it does

- Host: `hub.sensorly.dev`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.
- Whether the code calls this address in production. The map found the address as a text in the code.

## Uses

None.

## Used by

- [Rails app `.`](../ruby-app/@root.md) · approximate · 1 relation of a part inside · [`app/services/sensor_hub.rb:4`](../../../app/services/sensor_hub.rb#L4)

Indirect: 3 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot("Rails app . · website")
  outside_service__web_address_sensorly_Ddev[/"web address hub.sensorly.dev"/]:::this
  ruby_app___Aroot -.-> outside_service__web_address_sensorly_Ddev
  classDef this stroke-width:3px
```
