---
type: Part
title: "Ruby file app/models/customer.rb"
description: "A person who brings bikes to the workshop."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails models `app/models`](../models.md) › Ruby file `app/models/customer.rb`

# Ruby file `app/models/customer.rb`

- Kind: Ruby file
- Code: [`app/models/customer.rb`](../../../../../../app/models/customer.rb)
- Base class: `ApplicationRecord`

## What it does

> A person who brings bikes to the workshop.

## Entry points and pages

None.

## Uses

- [Ruby file `app/models/bike.rb`](bike~2erb.md) · approximate · `has_many :bikes` · [`app/models/customer.rb:3`](../../../../../../app/models/customer.rb#L3)

Indirect: 5 more parts, through the parts above.

## Used by

- [Ruby file `app/models/bike.rb`](bike~2erb.md) · approximate · `belongs_to :customer` · [`app/models/bike.rb:3`](../../../../../../app/models/bike.rb#L3)
- [Rails controllers `app/controllers`](../controllers.md) · approximate · 2 relations of parts inside · [`app/controllers/bikes_controller.rb:41`](../../../../../../app/controllers/bikes_controller.rb#L41)

Indirect: 6 more parts, through the parts above.

## Addresses to check

- `/`, `/bikes`, `/customers`, `/customers/:customer_id/bikes`, `/customers/:customer_id/bikes/new`, `/customers/:id`, `/customers/:id/edit`, `/customers/new`, `/invoices`, `/invoices/:id`, `/repairs`, `/repairs/:id`, approximate: `/invoices/:id/pay`, `/repairs/:id/finish`, `/repairs/:repair_id/invoice`

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__models__bike_T2erb["Ruby file bike.rb"]
  ruby_app___Aroot__app__models__customer_T2erb["Ruby file customer.rb"]:::this
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  ruby_app___Aroot__app__models__bike_T2erb -.-> ruby_app___Aroot__app__models__customer_T2erb
  ruby_app___Aroot__app__models__customer_T2erb -.-> ruby_app___Aroot__app__models__bike_T2erb
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models__customer_T2erb
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
