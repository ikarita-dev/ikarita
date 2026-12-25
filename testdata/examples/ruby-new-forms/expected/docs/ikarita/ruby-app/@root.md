---
type: Part
title: "Rails app ."
description: "Notes that a team shares."
x-ikarita-format: "1"
---

[Map](../README.md) › Rails app `.`

# Rails app `.`

- Kind: Rails app
- Output: website
- Code: [`config/application.rb`](../../../config/application.rb)
- Tags: `rails`
- Module: `Notes`

## What it does

> Notes that a team shares.

Not on the map: 1 script.

## Entry points and pages

- REST `DELETE /notes/:id` · [Ruby file `app/controllers/notes_controller.rb`](@root/app/controllers/notes_controller~2erb.md) · [`app/controllers/notes_controller.rb:6`](../../../app/controllers/notes_controller.rb#L6)
- REST `GET /notes` · [Ruby file `app/controllers/notes_controller.rb`](@root/app/controllers/notes_controller~2erb.md) · [`app/controllers/notes_controller.rb:4`](../../../app/controllers/notes_controller.rb#L4)

## Uses

- [SQLite database `SQLite`](../data-store/database-sqlite.md) · exact · package `sqlite3`, and 1 relation of a part inside · [`Gemfile:5`](../../../Gemfile#L5)
- [error tracking `Sentry`](../outside-service/service-sentry.md) · exact · package `sentry-ruby`, and 1 relation of a part inside · [`Gemfile:4`](../../../Gemfile#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]
  ruby_app___Aroot("Rails app . · website"):::this
  outside_service__service_sentry[/"error tracking Sentry"/]
  ruby_app___Aroot --> data_store__database_sqlite
  ruby_app___Aroot --> outside_service__service_sentry
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 2 related parts outside and 3 relations.

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  outside_service__service_sentry[/"error tracking Sentry"/]:::outside
  subgraph ruby_app___Aroot ["Rails app . · website"]
    ruby_app___Aroot__config["settings config"]
    ruby_app___Aroot__app["folder app"]
  end
  ruby_app___Aroot__config --> ruby_app___Aroot__app
  ruby_app___Aroot__app --> data_store__database_sqlite
  ruby_app___Aroot__app --> outside_service__service_sentry
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [settings `config`](@root/config.md) · Settings: files `1 .rb, 1 .yml`. · uses 1, used by 0

### Row 2

- [folder `app`](@root/app.md) · No description yet. · uses 2, used by 1
