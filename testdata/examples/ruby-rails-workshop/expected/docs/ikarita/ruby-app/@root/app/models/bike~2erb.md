---
type: Part
title: "Ruby file app/models/bike.rb"
description: "One bike of a customer, known by its frame number."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails models `app/models`](../models.md) › Ruby file `app/models/bike.rb`

# Ruby file `app/models/bike.rb`

- Kind: Ruby file
- Code: [`app/models/bike.rb`](../../../../../../app/models/bike.rb)
- Base class: `ApplicationRecord`

## What it does

> One bike of a customer, known by its frame number.

## Entry points and pages

None.

## Uses

- [Ruby file `app/models/customer.rb`](customer~2erb.md) · approximate · `belongs_to :customer` · [`app/models/bike.rb:3`](../../../../../../app/models/bike.rb#L3)
- [Ruby file `app/models/repair.rb`](repair~2erb.md) · approximate · `has_many :repairs` · [`app/models/bike.rb:4`](../../../../../../app/models/bike.rb#L4)

Indirect: 4 more parts, through the parts above.

## Used by

- [Ruby file `app/models/customer.rb`](customer~2erb.md) · approximate · `has_many :bikes` · [`app/models/customer.rb:3`](../../../../../../app/models/customer.rb#L3)
- [Ruby file `app/models/repair.rb`](repair~2erb.md) · approximate · `belongs_to :bike` · [`app/models/repair.rb:5`](../../../../../../app/models/repair.rb#L5)
- [Rails controllers `app/controllers`](../controllers.md) · approximate · 1 relation of a part inside · [`app/controllers/bikes_controller.rb:6`](../../../../../../app/controllers/bikes_controller.rb#L6)

Indirect: 5 more parts, through the parts above.

## Addresses to check

- `/`, `/bikes`, `/bikes/:id`, `/bikes/:id/edit`, `/customers/:customer_id/bikes`, `/customers/:customer_id/bikes/new`, `/customers/:id`, `/invoices`, `/invoices/:id`, `/repairs`, `/repairs/:id`, `/repairs/:id/edit`, `/repairs/new`, approximate: `/invoices/:id/pay`, `/repairs/:id/finish`, `/repairs/:repair_id/invoice`

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__models__bike_T2erb["Ruby file bike.rb"]:::this
  ruby_app___Aroot__app__models__customer_T2erb["Ruby file customer.rb"]
  ruby_app___Aroot__app__models__repair_T2erb["Ruby file repair.rb"]
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  ruby_app___Aroot__app__models__bike_T2erb -.-> ruby_app___Aroot__app__models__customer_T2erb
  ruby_app___Aroot__app__models__bike_T2erb -.-> ruby_app___Aroot__app__models__repair_T2erb
  ruby_app___Aroot__app__models__customer_T2erb -.-> ruby_app___Aroot__app__models__bike_T2erb
  ruby_app___Aroot__app__models__repair_T2erb -.-> ruby_app___Aroot__app__models__bike_T2erb
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models__bike_T2erb
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
