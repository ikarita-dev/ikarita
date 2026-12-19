---
type: Part
title: "SQLite database SQLite"
description: "SQLite database."
x-ikarita-format: "1"
---

[Map](../README.md) › SQLite database `SQLite`

# SQLite database `SQLite`

- Kind: SQLite database
- Code: [`api/app/models/application_record.rb:2`](../../../api/app/models/application_record.rb#L2)

## Used for

`api › app › models ›`

- [Ruby file `api/app/models/application_record.rb`](../ruby-app/api/app/models/application_record~2erb.md): The base of the models of the API. Package `activerecord`.

## What it does

- Package: `activerecord in api/Gemfile`
- Prisma schema: [`api/config/database.yml`](../../../api/config/database.yml)

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [Rails app `api`](../ruby-app/api.md) · exact · 1 relation of a part inside · [`api/app/models/application_record.rb:2`](../../../api/app/models/application_record.rb#L2)

## Neighbours

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::this
  ruby_app__api("Rails app api · website")
  ruby_app__api --> data_store__database_sqlite
  classDef this stroke-width:3px
```
