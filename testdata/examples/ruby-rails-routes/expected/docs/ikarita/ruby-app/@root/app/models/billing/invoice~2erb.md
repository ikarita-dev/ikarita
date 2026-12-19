---
type: Part
title: "Ruby file app/models/billing/invoice.rb"
description: "The bill of one appointment."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Rails app `.`](../../../../@root.md) › [folder `app`](../../../app.md) › [Rails models `app/models`](../../models.md) › [folder `app/models/billing`](../billing.md) › Ruby file `app/models/billing/invoice.rb`

# Ruby file `app/models/billing/invoice.rb`

- Kind: Ruby file
- Code: [`app/models/billing/invoice.rb`](../../../../../../../app/models/billing/invoice.rb)
- Base class: `ApplicationRecord`

## What it does

> The bill of one appointment.

## Entry points and pages

None.

## Uses

- [Ruby file `app/models/appointment.rb`](../appointment~2erb.md) · approximate · constant `belongs_to :appointment` · [`app/models/billing/invoice.rb:4`](../../../../../../../app/models/billing/invoice.rb#L4)

## Used by

- [Ruby file `app/models/appointment.rb`](../appointment~2erb.md) · approximate · constant `has_one :invoice` · [`app/models/appointment.rb:5`](../../../../../../../app/models/appointment.rb#L5)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__models__appointment_T2erb["Ruby file appointment.rb"]:::outside
  ruby_app___Aroot__app__models__billing__invoice_T2erb["Ruby file invoice.rb"]:::this
  ruby_app___Aroot__app__models__appointment_T2erb -.-> ruby_app___Aroot__app__models__billing__invoice_T2erb
  ruby_app___Aroot__app__models__billing__invoice_T2erb -.-> ruby_app___Aroot__app__models__appointment_T2erb
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
