---
type: Part
title: "Rails models app/models"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `.`](../../@root.md) › [folder `app`](../app.md) › Rails models `app/models`

# Rails models `app/models`

- Kind: Rails models
- Code: [`app/models/application_record.rb`](../../../../../app/models/application_record.rb)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../../data-store/database-postgresql.md) · exact · 1 relation of a part inside · [`app/models/application_record.rb:1`](../../../../../app/models/application_record.rb#L1)
- [folder `lib`](../lib.md) · approximate · 1 relation of a part inside · [`app/models/order.rb:10`](../../../../../app/models/order.rb#L10)

## Used by

- [Rails controllers `app/controllers`](controllers.md) · approximate · 1 relation of a part inside · [`app/controllers/orders_controller.rb:4`](../../../../../app/controllers/orders_controller.rb#L4)
- [folder `app/services`](services.md) · approximate · 1 relation of a part inside · [`app/services/billing/refund.rb:10`](../../../../../app/services/billing/refund.rb#L10)

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]
  ruby_app___Aroot__app__models["Rails models models"]:::this
  ruby_app___Aroot__app__services["folder services"]
  ruby_app___Aroot__lib["folder lib"]:::outside
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__models --> data_store__database_postgresql
  ruby_app___Aroot__app__models -.-> ruby_app___Aroot__lib
  ruby_app___Aroot__app__services -.-> ruby_app___Aroot__app__models
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 4 parts inside, 4 related parts outside and 7 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  ruby_app___Aroot__app__services["folder services"]:::outside
  ruby_app___Aroot__lib["folder lib"]:::outside
  subgraph ruby_app___Aroot__app__models ["Rails models models"]
    ruby_app___Aroot__app__models__application_Urecord_T2erb["Ruby file application_record.rb"]
    ruby_app___Aroot__app__models__customer_T2erb["Ruby file customer.rb"]
    ruby_app___Aroot__app__models__order_T2erb["Ruby file order.rb"]
    ruby_app___Aroot__app__models__concerns["Rails concerns concerns"]
  end
  ruby_app___Aroot__app__models__application_Urecord_T2erb --> data_store__database_postgresql
  ruby_app___Aroot__app__models__customer_T2erb -.-> ruby_app___Aroot__app__models__order_T2erb
  ruby_app___Aroot__app__models__order_T2erb -.-> ruby_app___Aroot__app__models__customer_T2erb
  ruby_app___Aroot__app__models__order_T2erb -.-> ruby_app___Aroot__app__models__concerns
  ruby_app___Aroot__app__models__order_T2erb -.-> ruby_app___Aroot__lib
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models__order_T2erb
  ruby_app___Aroot__app__services -.-> ruby_app___Aroot__app__models__order_T2erb
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `app/models/application_record.rb`](models/application_record~2erb.md) · No description in the code. · uses 1, used by 0
- [Ruby file `app/models/customer.rb`](models/customer~2erb.md) · No description in the code. · uses 1, used by 1

### Row 2

- [Ruby file `app/models/order.rb`](models/order~2erb.md) · One purchase of a customer: its lines, its total and its state. · uses 3, used by 3
- [Rails concerns `app/models/concerns`](models/concerns.md) · No description in the code. · uses 0, used by 1
