---
type: Part
title: "web address api.skyfacts.dev"
description: "Web address."
x-ikarita-format: "1"
---

[Map](../README.md) › web address `api.skyfacts.dev`

# web address `api.skyfacts.dev`

- Kind: web address
- Role: outside service
- Code: [`app/services/weather_client.rb:3`](../../../app/services/weather_client.rb#L3)

## Used for

`. › app › services ›`

- [Ruby file `app/services/weather_client.rb`](../ruby-app/@root/app/services/weather_client~2erb.md): Reads the forecast of the next day. Address `api.skyfacts.dev`.

## What it does

- Host: `api.skyfacts.dev`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.
- Whether the code calls this address in production. The map found the address as a text in the code.

## Uses

None.

## Used by

- [Rails app `.`](../ruby-app/@root.md) · approximate · 1 relation of a part inside · [`app/services/weather_client.rb:3`](../../../app/services/weather_client.rb#L3)

Indirect: 3 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot("Rails app . · website")
  outside_service__web_address_skyfacts_Ddev[/"web address api.skyfacts.dev"/]:::this
  ruby_app___Aroot -.-> outside_service__web_address_skyfacts_Ddev
  classDef this stroke-width:3px
```
