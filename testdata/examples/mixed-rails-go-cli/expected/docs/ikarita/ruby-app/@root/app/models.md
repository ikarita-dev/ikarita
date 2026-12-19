---
type: Part
title: "folder app/models"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `shop`](../../@root.md) › [folder `app`](../app.md) › folder `app/models`

# folder `app/models`

- Kind: folder
- Code: [`app/models/application_record.rb`](../../../../../app/models/application_record.rb)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [folder `lib`](../lib.md) · approximate · 1 relation of a part inside · [`app/models/order.rb:10`](../../../../../app/models/order.rb#L10)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__models["folder models"]:::this
  ruby_app___Aroot__lib["folder lib"]:::outside
  ruby_app___Aroot__app__models -.-> ruby_app___Aroot__lib
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 3 parts inside, 1 related part outside and 3 relations.

```mermaid
flowchart TB
  ruby_app___Aroot__lib["folder lib"]:::outside
  subgraph ruby_app___Aroot__app__models ["folder models"]
    ruby_app___Aroot__app__models__application_Urecord_T2erb["Ruby file application_record.rb"]
    ruby_app___Aroot__app__models__order_T2erb["Ruby file order.rb"]
    ruby_app___Aroot__app__models__concerns["folder concerns"]
  end
  ruby_app___Aroot__app__models__order_T2erb -.-> ruby_app___Aroot__app__models__application_Urecord_T2erb
  ruby_app___Aroot__app__models__order_T2erb -.-> ruby_app___Aroot__app__models__concerns
  ruby_app___Aroot__app__models__order_T2erb -.-> ruby_app___Aroot__lib
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `app/models/order.rb`](models/order~2erb.md) · One purchase of a customer: its lines, its total and its state. · uses 3, used by 0

### Row 2

- [Ruby file `app/models/application_record.rb`](models/application_record~2erb.md) · No description in the code. · uses 0, used by 1
- [folder `app/models/concerns`](models/concerns.md) · No description in the code. · uses 0, used by 1
