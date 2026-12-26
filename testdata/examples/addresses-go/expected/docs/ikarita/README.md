---
type: Map
title: "Map of this repository"
description: "The map of the architecture of this repository, made from its code by ikarita."
x-ikarita-format: "1"
x-ikarita-version: "0.0.0"
---

# Map of this repository

ikarita writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `ikarita map`. Each part has a page. This page shows the parts at the top of the repository.

## What the map did not look for

- Go code that build constraints exclude for linux/amd64
- Go imports that a replace directive sends to a different module
- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- addresses whose host is not a fixed text
  - [`main.go:19`](../../main.go#L19)
- calls over the network with no fixed address or path in the code
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- static folders of Go code in a library other than net/http, Gin, Echo and Fiber
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

0 of 3 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

## The top of the repository

The top of the repository has 4 parts and 3 relations.

```mermaid
flowchart TB
  go_module___Aroot{{"Go module example.com/pay"}}
  outside_service__service_postmark[/"email service Postmark"/]
  outside_service__service_stripe[/"payment service Stripe"/]
  outside_service__web_address_weather_Dgov[/"web address api.weather.gov"/]
  go_module___Aroot -.-> outside_service__service_postmark
  go_module___Aroot -.-> outside_service__service_stripe
  go_module___Aroot -.-> outside_service__web_address_weather_Dgov
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores and the outside services are in the last rows.

### Row 1

- [Go module `example.com/pay`](go-module/@root.md) · Command pay takes payments and sends the receipts. · uses 3, used by 0

### Row 2

- [email service `Postmark`](outside-service/service-postmark.md) · Email service. · uses 0, used by 1
- [payment service `Stripe`](outside-service/service-stripe.md) · Payment service. · uses 0, used by 1
- [web address `api.weather.gov`](outside-service/web-address-weather.gov.md) · Web address. · uses 0, used by 1
