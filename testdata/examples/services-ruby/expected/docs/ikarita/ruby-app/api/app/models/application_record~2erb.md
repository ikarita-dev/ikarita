---
type: Part
title: "Ruby file api/app/models/application_record.rb"
description: "The base of the models of the API."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `api`](../../../api.md) › [folder `api/app`](../../app.md) › [Rails models `api/app/models`](../models.md) › Ruby file `api/app/models/application_record.rb`

# Ruby file `api/app/models/application_record.rb`

- Kind: Ruby file
- Code: [`api/app/models/application_record.rb`](../../../../../../api/app/models/application_record.rb)

## What it does

> The base of the models of the API.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../../../data-store/database-postgresql.md) · exact · package `activerecord` · [`api/app/models/application_record.rb:2`](../../../../../../api/app/models/application_record.rb#L2)
- [SQLite database `SQLite`](../../../../data-store/database-sqlite.md) · exact · package `activerecord` · [`api/app/models/application_record.rb:2`](../../../../../../api/app/models/application_record.rb#L2)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  ruby_app__api__app__models__application_Urecord_T2erb["Ruby file application_record.rb"]:::this
  ruby_app__api__app__models__application_Urecord_T2erb --> data_store__database_postgresql
  ruby_app__api__app__models__application_Urecord_T2erb --> data_store__database_sqlite
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
