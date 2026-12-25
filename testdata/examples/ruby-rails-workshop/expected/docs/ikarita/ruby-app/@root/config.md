---
type: Part
title: "settings config"
description: "Settings: files `8 .rb, 2 .yml`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Rails app `.`](../@root.md) › settings `config`

# settings `config`

- Kind: settings
- Code: [`config/`](../../../../config/)

## What it does

- Files: `8 .rb, 2 .yml`
- Folders: `environments, initializers`

## Entry points and pages

None.

## Uses

- [folder `app`](app.md) · exact · 6 relations of parts inside · [`config/routes.rb:7`](../../../../config/routes.rb#L7)
- [payment service `Stripe`](../../outside-service/service-stripe.md) · exact · package `stripe` · [`config/initializers/stripe.rb:1`](../../../../config/initializers/stripe.rb#L1)

Indirect: 3 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::this
  ruby_app___Aroot__app["folder app"]
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  ruby_app___Aroot__config --> ruby_app___Aroot__app
  ruby_app___Aroot__config --> outside_service__service_stripe
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  ruby_app___Aroot__app["folder app"]:::outside
  subgraph ruby_app___Aroot__config ["settings config"]
    ruby_app___Aroot__config__routes_T2erb["routes routes.rb"]
  end
  ruby_app___Aroot__config__routes_T2erb --> ruby_app___Aroot__app
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [routes `config/routes.rb`](config/routes~2erb.md) · Routes. · uses 1, used by 0
