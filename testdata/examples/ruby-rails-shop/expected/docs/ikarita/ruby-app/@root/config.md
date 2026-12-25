---
type: Part
title: "settings config"
description: "Settings: files `2 .rb, 1 .yml`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Rails app `.`](../@root.md) › settings `config`

# settings `config`

- Kind: settings
- Code: [`config/`](../../../../config/)

## What it does

- Files: `2 .rb, 1 .yml`
- Folders: `initializers`

## Entry points and pages

None.

## Uses

- [payment service `Stripe`](../../outside-service/service-stripe.md) · exact · package `stripe` · [`config/initializers/stripe.rb:1`](../../../../config/initializers/stripe.rb#L1)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::this
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  ruby_app___Aroot__config --> outside_service__service_stripe
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
