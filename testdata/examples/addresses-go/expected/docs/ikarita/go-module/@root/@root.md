---
type: Part
title: "Go package ."
description: "Command pay takes payments and sends the receipts."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `example.com/pay`](../@root.md) › Go package `.`

# Go package `.`

- Kind: Go package
- Output: binary
- Code: [`main.go`](../../../../main.go)

## What it does

> Command pay takes payments and sends the receipts.

## Entry points and pages

None.

## Uses

- [Go package `weather`](weather.md) · exact · Go import · [`main.go:9`](../../../../main.go#L9)
- [email service `Postmark`](../../outside-service/service-postmark.md) · approximate · address `api.postmarkapp.com` · [`main.go:12`](../../../../main.go#L12)
- [payment service `Stripe`](../../outside-service/service-stripe.md) · approximate · address `api.stripe.com` · [`main.go:15`](../../../../main.go#L15)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  go_module___Aroot___Aroot[["Go package . · binary"]]:::this
  go_module___Aroot__weather[["Go package weather · library"]]
  outside_service__service_postmark[/"email service Postmark"/]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  go_module___Aroot___Aroot --> go_module___Aroot__weather
  go_module___Aroot___Aroot -.-> outside_service__service_postmark
  go_module___Aroot___Aroot -.-> outside_service__service_stripe
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
