---
type: Part
title: "Rails models api/app/models"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `api`](../../api.md) › [folder `api/app`](../app.md) › Rails models `api/app/models`

# Rails models `api/app/models`

- Kind: Rails models
- Code: [`api/app/models/application_record.rb`](../../../../../api/app/models/application_record.rb)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../../data-store/database-postgresql.md) · exact · 1 relation of a part inside · [`api/app/models/application_record.rb:2`](../../../../../api/app/models/application_record.rb#L2)
- [SQLite database `SQLite`](../../../data-store/database-sqlite.md) · exact · 1 relation of a part inside · [`api/app/models/application_record.rb:2`](../../../../../api/app/models/application_record.rb#L2)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  ruby_app__api__app__models["Rails models models"]:::this
  ruby_app__api__app__models --> data_store__database_postgresql
  ruby_app__api__app__models --> data_store__database_sqlite
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  subgraph ruby_app__api__app__models ["Rails models models"]
    ruby_app__api__app__models__application_Urecord_T2erb["Ruby file application_record.rb"]
  end
  ruby_app__api__app__models__application_Urecord_T2erb --> data_store__database_postgresql
  ruby_app__api__app__models__application_Urecord_T2erb --> data_store__database_sqlite
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `api/app/models/application_record.rb`](models/application_record~2erb.md) · The base of the models of the API. · uses 2, used by 0
