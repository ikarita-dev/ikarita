---
type: Part
title: "SQLite database SQLite"
description: "SQLite database."
x-ikarita-format: "1"
---

[Map](../README.md) › SQLite database `SQLite`

# SQLite database `SQLite`

- Kind: SQLite database
- Code: [`Gemfile:5`](../../../Gemfile#L5)

## Used for

`. › app › models ›`

- [Ruby file `app/models/note.rb`](../ruby-app/@root/app/models/note~2erb.md): One note of the team. Package `activerecord`.

## What it does

- Package: `activerecord in Gemfile`
- Package: `sqlite3 in Gemfile`
- engine set in: [`config/database.yml:2`](../../../config/database.yml#L2)

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [Rails app `.`](../ruby-app/@root.md) · exact · package `sqlite3`, and 1 relation of a part inside · [`Gemfile:5`](../../../Gemfile#L5)

## Neighbours

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::this
  ruby_app___Aroot("Rails app . · website")
  ruby_app___Aroot --> data_store__database_sqlite
  classDef this stroke-width:3px
```
