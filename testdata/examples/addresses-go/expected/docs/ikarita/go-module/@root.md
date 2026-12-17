---
type: Part
title: "Go module example.com/pay"
description: "Command pay takes payments and sends the receipts."
x-ikarita-format: "1"
---

[Map](../README.md) › Go module `example.com/pay`

# Go module `example.com/pay`

- Kind: Go module
- Code: [`go.mod`](../../../go.mod)

## What it does

> Command pay takes payments and sends the receipts.

## Entry points and pages

None.

## Uses

- [email service `Postmark`](../outside-service/service-postmark.md) · approximate · 1 relation of a part inside · [`main.go:12`](../../../main.go#L12)
- [payment service `Stripe`](../outside-service/service-stripe.md) · approximate · 1 relation of a part inside · [`main.go:15`](../../../main.go#L15)
- [web address `api.weather.gov`](../outside-service/web-address-weather.gov.md) · approximate · 1 relation of a part inside · [`weather/weather.go:11`](../../../weather/weather.go#L11)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  go_module___Aroot{{"Go module example.com/pay"}}:::this
  outside_service__service_postmark[/"email service Postmark"/]
  outside_service__service_stripe[/"payment service Stripe"/]
  outside_service__web_address_weather_Dgov[/"web address api.weather.gov"/]
  go_module___Aroot -.-> outside_service__service_postmark
  go_module___Aroot -.-> outside_service__service_stripe
  go_module___Aroot -.-> outside_service__web_address_weather_Dgov
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 3 related parts outside and 4 relations.

```mermaid
flowchart TB
  outside_service__service_postmark[/"email service Postmark"/]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  outside_service__web_address_weather_Dgov[/"web address api.weather.gov"/]:::outside
  subgraph go_module___Aroot ["Go module example.com/pay"]
    go_module___Aroot___Aroot[["Go package . · binary"]]
    go_module___Aroot__weather[["Go package weather · library"]]
  end
  go_module___Aroot___Aroot --> go_module___Aroot__weather
  go_module___Aroot___Aroot -.-> outside_service__service_postmark
  go_module___Aroot___Aroot -.-> outside_service__service_stripe
  go_module___Aroot__weather -.-> outside_service__web_address_weather_Dgov
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Go package `.`](@root/@root.md) · binary · Command pay takes payments and sends the receipts. · uses 3, used by 0

### Row 2

- [Go package `weather`](@root/weather.md) · library · Package weather reads the forecast. · uses 1, used by 1
