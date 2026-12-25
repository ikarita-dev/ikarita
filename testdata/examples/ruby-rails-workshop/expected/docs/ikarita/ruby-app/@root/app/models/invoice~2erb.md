---
type: Part
title: "Ruby file app/models/invoice.rb"
description: "What a customer pays for one repair."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails models `app/models`](../models.md) › Ruby file `app/models/invoice.rb`

# Ruby file `app/models/invoice.rb`

- Kind: Ruby file
- Code: [`app/models/invoice.rb`](../../../../../../app/models/invoice.rb)
- Base class: `ApplicationRecord`

## What it does

> What a customer pays for one repair.

## Entry points and pages

None.

## Uses

- [Ruby file `app/models/repair.rb`](repair~2erb.md) · approximate · `belongs_to :repair` · [`app/models/invoice.rb:3`](../../../../../../app/models/invoice.rb#L3)

Indirect: 5 more parts, through the parts above.

## Used by

- [Ruby file `app/models/repair.rb`](repair~2erb.md) · approximate · `has_one :invoice` · [`app/models/repair.rb:9`](../../../../../../app/models/repair.rb#L9)
- [Rails controllers `app/controllers`](../controllers.md) · approximate · 1 relation of a part inside · [`app/controllers/invoices_controller.rb:6`](../../../../../../app/controllers/invoices_controller.rb#L6)

Indirect: 6 more parts, through the parts above.

## Addresses to check

- `/invoices`, `/invoices/:id`, `/invoices/:id/paid`, `/invoices/:id/pay`, `/repairs/:id`, `/repairs/:repair_id/invoice`

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__models__invoice_T2erb["Ruby file invoice.rb"]:::this
  ruby_app___Aroot__app__models__repair_T2erb["Ruby file repair.rb"]
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  ruby_app___Aroot__app__models__invoice_T2erb -.-> ruby_app___Aroot__app__models__repair_T2erb
  ruby_app___Aroot__app__models__repair_T2erb -.-> ruby_app___Aroot__app__models__invoice_T2erb
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models__invoice_T2erb
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
