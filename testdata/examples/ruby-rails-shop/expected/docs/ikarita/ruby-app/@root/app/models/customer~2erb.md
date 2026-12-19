---
type: Part
title: "Ruby file app/models/customer.rb"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails models `app/models`](../models.md) › Ruby file `app/models/customer.rb`

# Ruby file `app/models/customer.rb`

- Kind: Ruby file
- Code: [`app/models/customer.rb`](../../../../../../app/models/customer.rb)
- Base class: `ApplicationRecord`

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [Ruby file `app/models/order.rb`](order~2erb.md) · approximate · constant `has_many :orders` · [`app/models/customer.rb:2`](../../../../../../app/models/customer.rb#L2)

Indirect: 2 more parts, through the parts above.

## Used by

- [Ruby file `app/models/order.rb`](order~2erb.md) · approximate · constant `belongs_to :customer` · [`app/models/order.rb:7`](../../../../../../app/models/order.rb#L7)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__models__customer_T2erb["Ruby file customer.rb"]:::this
  ruby_app___Aroot__app__models__order_T2erb["Ruby file order.rb"]
  ruby_app___Aroot__app__models__customer_T2erb -.-> ruby_app___Aroot__app__models__order_T2erb
  ruby_app___Aroot__app__models__order_T2erb -.-> ruby_app___Aroot__app__models__customer_T2erb
  classDef this stroke-width:3px
```
