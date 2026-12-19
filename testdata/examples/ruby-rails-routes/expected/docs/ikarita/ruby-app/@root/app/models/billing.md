---
type: Part
title: "folder app/models/billing"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails models `app/models`](../models.md) › folder `app/models/billing`

# folder `app/models/billing`

- Kind: folder
- Code: [`app/models/billing/invoice.rb`](../../../../../../app/models/billing/invoice.rb)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [Ruby file `app/models/appointment.rb`](appointment~2erb.md) · approximate · 1 relation of a part inside · [`app/models/billing/invoice.rb:4`](../../../../../../app/models/billing/invoice.rb#L4)

Indirect: 3 more parts, through the parts above.

## Used by

- [Ruby file `app/models/appointment.rb`](appointment~2erb.md) · approximate · 1 relation of a part inside · [`app/models/appointment.rb:5`](../../../../../../app/models/appointment.rb#L5)

Indirect: 5 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__models__appointment_T2erb["Ruby file appointment.rb"]
  ruby_app___Aroot__app__models__billing["folder billing"]:::this
  ruby_app___Aroot__app__models__appointment_T2erb -.-> ruby_app___Aroot__app__models__billing
  ruby_app___Aroot__app__models__billing -.-> ruby_app___Aroot__app__models__appointment_T2erb
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  ruby_app___Aroot__app__models__appointment_T2erb["Ruby file appointment.rb"]:::outside
  subgraph ruby_app___Aroot__app__models__billing ["folder billing"]
    ruby_app___Aroot__app__models__billing__invoice_T2erb["Ruby file invoice.rb"]
  end
  ruby_app___Aroot__app__models__appointment_T2erb -.-> ruby_app___Aroot__app__models__billing__invoice_T2erb
  ruby_app___Aroot__app__models__billing__invoice_T2erb -.-> ruby_app___Aroot__app__models__appointment_T2erb
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `app/models/billing/invoice.rb`](billing/invoice~2erb.md) · The bill of one appointment. · uses 1, used by 1
