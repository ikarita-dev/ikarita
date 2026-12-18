---
type: Part
title: "web address api.weather.gov"
description: "Web address."
x-ikarita-format: "1"
---

[Map](../README.md) › web address `api.weather.gov`

# web address `api.weather.gov`

- Kind: web address
- Role: outside service
- Code: [`weather/weather.go:11`](../../../weather/weather.go#L11)

## Used for

`example.com/pay ›`

- [Go package `weather`](../go-module/@root/weather.md): Package weather reads the forecast. Address `api.weather.gov`.

## What it does

- Host: `api.weather.gov`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.
- Whether the code calls this address in production. The map found the address as a text in the code.

## Uses

None.

## Used by

- [Go module `example.com/pay`](../go-module/@root.md) · approximate · 1 relation of a part inside · [`weather/weather.go:11`](../../../weather/weather.go#L11)

## Neighbours

```mermaid
flowchart TB
  go_module___Aroot{{"Go module example.com/pay"}}
  outside_service__web_address_weather_Dgov[/"web address api.weather.gov"/]:::this
  go_module___Aroot -.-> outside_service__web_address_weather_Dgov
  classDef this stroke-width:3px
```
