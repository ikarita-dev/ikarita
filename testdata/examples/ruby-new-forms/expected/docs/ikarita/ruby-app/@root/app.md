---
type: Part
title: "folder app"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Rails app `.`](../@root.md) › folder `app`

# folder `app`

- Kind: folder
- Code: [`app/controllers/notes_controller.rb`](../../../../app/controllers/notes_controller.rb)

## What it does

No description yet.

## Entry points and pages

- REST `DELETE /notes/:id` · [Ruby file `app/controllers/notes_controller.rb`](app/controllers/notes_controller~2erb.md) · [`app/controllers/notes_controller.rb:6`](../../../../app/controllers/notes_controller.rb#L6)
- REST `GET /notes` · [Ruby file `app/controllers/notes_controller.rb`](app/controllers/notes_controller~2erb.md) · [`app/controllers/notes_controller.rb:4`](../../../../app/controllers/notes_controller.rb#L4)

## Uses

- [SQLite database `SQLite`](../../data-store/database-sqlite.md) · exact · 1 relation of a part inside · [`app/models/note.rb:2`](../../../../app/models/note.rb#L2)
- [error tracking `Sentry`](../../outside-service/service-sentry.md) · exact · 1 relation of a part inside · [`app/helpers/cards_helper.rb:7`](../../../../app/helpers/cards_helper.rb#L7)

## Used by

- [settings `config`](config.md) · exact · 1 relation of a part inside · [`config/routes.rb:2`](../../../../config/routes.rb#L2)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  ruby_app___Aroot__app["folder app"]:::this
  outside_service__service_sentry[/"error tracking Sentry"/]:::outside
  ruby_app___Aroot__config --> ruby_app___Aroot__app
  ruby_app___Aroot__app --> data_store__database_sqlite
  ruby_app___Aroot__app --> outside_service__service_sentry
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 3 parts inside, 3 related parts outside and 4 relations.

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  outside_service__service_sentry[/"error tracking Sentry"/]:::outside
  subgraph ruby_app___Aroot__app ["folder app"]
    ruby_app___Aroot__app__controllers["Rails controllers controllers"]
    ruby_app___Aroot__app__helpers["view helpers helpers"]
    ruby_app___Aroot__app__models["Rails models models"]
  end
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__helpers --> outside_service__service_sentry
  ruby_app___Aroot__app__models --> data_store__database_sqlite
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Rails controllers `app/controllers`](app/controllers.md) · No description yet. · uses 1, used by 1
- [view helpers `app/helpers`](app/helpers.md) · No description yet. · uses 1, used by 0

### Row 2

- [Rails models `app/models`](app/models.md) · No description yet. · uses 1, used by 1
