---
type: Part
title: "Go package weather"
description: "Package weather reads the forecast."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `example.com/pay`](../@root.md) › Go package `weather`

# Go package `weather`

- Kind: Go package
- Output: library
- Code: [`weather/weather.go`](../../../../weather/weather.go)

## What it does

> Package weather reads the forecast.

## Entry points and pages

None.

## Uses

- [web address `api.weather.gov`](../../outside-service/web-address-weather.gov.md) · approximate · address `api.weather.gov` · [`weather/weather.go:11`](../../../../weather/weather.go#L11)

## Used by

- [Go package `.`](@root.md) · exact · Go import · [`main.go:9`](../../../../main.go#L9)

## Neighbours

```mermaid
flowchart TB
  go_module___Aroot___Aroot[["Go package . · binary"]]
  go_module___Aroot__weather[["Go package weather · library"]]:::this
  outside_service__web_address_weather_Dgov[/"web address api.weather.gov"/]:::outside
  go_module___Aroot___Aroot --> go_module___Aroot__weather
  go_module___Aroot__weather -.-> outside_service__web_address_weather_Dgov
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
