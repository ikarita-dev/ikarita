---
type: Part
title: "Rails concerns app/models/concerns"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails models `app/models`](../models.md) › Rails concerns `app/models/concerns`

# Rails concerns `app/models/concerns`

- Kind: Rails concerns
- Code: [`app/models/concerns/priceable.rb`](../../../../../../app/models/concerns/priceable.rb)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Ruby file `app/models/order.rb`](order~2erb.md) · approximate · 1 relation of a part inside · [`app/models/order.rb:5`](../../../../../../app/models/order.rb#L5)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__models__order_T2erb["Ruby file order.rb"]
  ruby_app___Aroot__app__models__concerns["Rails concerns concerns"]:::this
  ruby_app___Aroot__app__models__order_T2erb -.-> ruby_app___Aroot__app__models__concerns
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  ruby_app___Aroot__app__models__order_T2erb["Ruby file order.rb"]:::outside
  subgraph ruby_app___Aroot__app__models__concerns ["Rails concerns concerns"]
    ruby_app___Aroot__app__models__concerns__priceable_T2erb["Ruby file priceable.rb"]
  end
  ruby_app___Aroot__app__models__order_T2erb -.-> ruby_app___Aroot__app__models__concerns__priceable_T2erb
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `app/models/concerns/priceable.rb`](concerns/priceable~2erb.md) · Gives a model a total from its lines. · uses 0, used by 1
