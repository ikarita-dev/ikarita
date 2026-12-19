---
type: Part
title: "folder app"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Rails app `.`](../@root.md) › folder `app`

# folder `app`

- Kind: folder
- Code: [`app/helpers/application_helper.rb`](../../../../app/helpers/application_helper.rb)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [payment service `Stripe`](../../outside-service/service-stripe.md) · exact · 1 relation of a part inside · [`app/services/billing/refund.rb:8`](../../../../app/services/billing/refund.rb#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app["folder app"]:::this
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  ruby_app___Aroot__app --> outside_service__service_stripe
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 3 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  subgraph ruby_app___Aroot__app ["folder app"]
    ruby_app___Aroot__app__helpers["view helpers helpers"]
    ruby_app___Aroot__app__models["Rails models models"]
    ruby_app___Aroot__app__services["folder services"]
  end
  ruby_app___Aroot__app__services -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__services --> outside_service__service_stripe
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [view helpers `app/helpers`](app/helpers.md) · No description in the code. · uses 0, used by 0
- [folder `app/services`](app/services.md) · No description in the code. · uses 2, used by 0

### Row 2

- [Rails models `app/models`](app/models.md) · No description in the code. · uses 0, used by 1
