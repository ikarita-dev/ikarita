---
type: Part
title: "Ruby file app/models/order.rb"
description: "One purchase of a customer: its lines, its total and its state."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `shop`](../../../@root.md) › [folder `app`](../../app.md) › [folder `app/models`](../models.md) › Ruby file `app/models/order.rb`

# Ruby file `app/models/order.rb`

- Kind: Ruby file
- Code: [`app/models/order.rb`](../../../../../../app/models/order.rb)

## What it does

> One purchase of a customer: its lines, its total and its state.

## Entry points and pages

None.

## Uses

- [Ruby file `app/models/application_record.rb`](application_record~2erb.md) · approximate · constant `ApplicationRecord` · [`app/models/order.rb:4`](../../../../../../app/models/order.rb#L4)
- [folder `app/models/concerns`](concerns.md) · approximate · 1 relation of a part inside · [`app/models/order.rb:5`](../../../../../../app/models/order.rb#L5)
- [folder `lib`](../../lib.md) · approximate · 1 relation of a part inside · [`app/models/order.rb:10`](../../../../../../app/models/order.rb#L10)

## Used by

- [folder `app/controllers`](../controllers.md) · approximate · 1 relation of a part inside · [`app/controllers/orders_controller.rb:4`](../../../../../../app/controllers/orders_controller.rb#L4)
- [folder `app/services`](../services.md) · approximate · 1 relation of a part inside · [`app/services/billing/refund.rb:10`](../../../../../../app/services/billing/refund.rb#L10)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__models__application_Urecord_T2erb["Ruby file application_record.rb"]
  ruby_app___Aroot__app__models__order_T2erb["Ruby file order.rb"]:::this
  ruby_app___Aroot__app__controllers["folder controllers"]:::outside
  ruby_app___Aroot__app__models__concerns["folder concerns"]
  ruby_app___Aroot__app__services["folder services"]:::outside
  ruby_app___Aroot__lib["folder lib"]:::outside
  ruby_app___Aroot__app__models__order_T2erb -.-> ruby_app___Aroot__app__models__application_Urecord_T2erb
  ruby_app___Aroot__app__models__order_T2erb -.-> ruby_app___Aroot__app__models__concerns
  ruby_app___Aroot__app__models__order_T2erb -.-> ruby_app___Aroot__lib
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models__order_T2erb
  ruby_app___Aroot__app__services -.-> ruby_app___Aroot__app__models__order_T2erb
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
