---
type: Part
title: "Rails models app/models"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `.`](../../@root.md) › [folder `app`](../app.md) › Rails models `app/models`

# Rails models `app/models`

- Kind: Rails models
- Code: [`app/models/application_record.rb`](../../../../../app/models/application_record.rb)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../../data-store/database-postgresql.md) · exact · 1 relation of a part inside · [`app/models/application_record.rb:1`](../../../../../app/models/application_record.rb#L1)

## Used by

- [Rails controllers `app/controllers`](controllers.md) · approximate · 1 relation of a part inside · [`app/controllers/concerts_controller.rb:4`](../../../../../app/controllers/concerts_controller.rb#L4)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]
  ruby_app___Aroot__app__models["Rails models models"]:::this
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__models --> data_store__database_postgresql
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 3 parts inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  subgraph ruby_app___Aroot__app__models ["Rails models models"]
    ruby_app___Aroot__app__models__application_Urecord_T2erb["Ruby file application_record.rb"]
    ruby_app___Aroot__app__models__concert_T2erb["Ruby file concert.rb"]
    ruby_app___Aroot__app__models__singer_T2erb["Ruby file singer.rb"]
  end
  ruby_app___Aroot__app__models__application_Urecord_T2erb --> data_store__database_postgresql
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models__concert_T2erb
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `app/models/application_record.rb`](models/application_record~2erb.md) · No description yet. · uses 1, used by 0
- [Ruby file `app/models/concert.rb`](models/concert~2erb.md) · A concert of the choir, with its poster. · uses 0, used by 1
- [Ruby file `app/models/singer.rb`](models/singer~2erb.md) · A person who sings in the choir. · uses 0, used by 0
