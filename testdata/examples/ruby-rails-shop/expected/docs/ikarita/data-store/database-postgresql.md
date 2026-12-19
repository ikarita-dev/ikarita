---
type: Part
title: "PostgreSQL database PostgreSQL"
description: "PostgreSQL database."
x-ikarita-format: "1"
---

[Map](../README.md) › PostgreSQL database `PostgreSQL`

# PostgreSQL database `PostgreSQL`

- Kind: PostgreSQL database
- Code: [`Gemfile:4`](../../../Gemfile#L4)

## Used for

`. › app › models ›`

- [Ruby file `app/models/application_record.rb`](../ruby-app/@root/app/models/application_record~2erb.md): No description in the code. Package `activerecord`.

## What it does

- Package: `activerecord in Gemfile`
- Package: `pg ~> 1.5 in Gemfile`
- Prisma schema: [`config/database.yml`](../../../config/database.yml)

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [Rails app `.`](../ruby-app/@root.md) · exact · package `pg`, and 1 relation of a part inside · [`Gemfile:4`](../../../Gemfile#L4)

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::this
  ruby_app___Aroot("Rails app . · website")
  ruby_app___Aroot --> data_store__database_postgresql
  classDef this stroke-width:3px
```
