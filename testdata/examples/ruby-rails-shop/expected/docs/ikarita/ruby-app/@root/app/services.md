---
type: Part
title: "folder app/services"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `.`](../../@root.md) › [folder `app`](../app.md) › folder `app/services`

# folder `app/services`

- Kind: folder
- Code: [`app/services/billing/refund.rb`](../../../../../app/services/billing/refund.rb)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [Rails models `app/models`](models.md) · approximate · 1 relation of a part inside · [`app/services/billing/refund.rb:10`](../../../../../app/services/billing/refund.rb#L10)

Indirect: 1 more part, through the parts above.

## Used by

- [Rails controllers `app/controllers`](controllers.md) · approximate · 1 relation of a part inside · [`app/controllers/orders_controller.rb:8`](../../../../../app/controllers/orders_controller.rb#L8)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]
  ruby_app___Aroot__app__models["Rails models models"]
  ruby_app___Aroot__app__services["folder services"]:::this
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__services
  ruby_app___Aroot__app__services -.-> ruby_app___Aroot__app__models
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  ruby_app___Aroot__app__models["Rails models models"]:::outside
  subgraph ruby_app___Aroot__app__services ["folder services"]
    ruby_app___Aroot__app__services__billing["folder billing"]
  end
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__services__billing
  ruby_app___Aroot__app__services__billing -.-> ruby_app___Aroot__app__models
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `app/services/billing`](services/billing.md) · No description in the code. · uses 1, used by 1
