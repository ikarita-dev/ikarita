---
type: Part
title: "Rails app ."
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../README.md) › Rails app `.`

# Rails app `.`

- Kind: Rails app
- Output: website
- Code: [`config/application.rb`](../../../config/application.rb)
- Tags: `rails`
- Module: `Garden`

## What it does

No description yet.

## Entry points and pages

- REST `GET /beds` · [Ruby file `app/controllers/beds_controller.rb`](@root/app/controllers/beds_controller~2erb.md) · [`app/controllers/beds_controller.rb:2`](../../../app/controllers/beds_controller.rb#L2)

## Uses

- [PostgreSQL database `PostgreSQL`](../data-store/database-postgresql.md) · exact · package `pg`, and 1 relation of a part inside · [`Gemfile:4`](../../../Gemfile#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  ruby_app___Aroot("Rails app . · website"):::this
  ruby_app___Aroot --> data_store__database_postgresql
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  subgraph ruby_app___Aroot ["Rails app . · website"]
    ruby_app___Aroot__config["settings config"]
    ruby_app___Aroot__app["folder app"]
  end
  ruby_app___Aroot__config --> ruby_app___Aroot__app
  ruby_app___Aroot__app --> data_store__database_postgresql
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [settings `config`](@root/config.md) · Settings: files `1 .rb, 1 .yml`. · uses 1, used by 0

### Row 2

- [folder `app`](@root/app.md) · No description yet. · uses 1, used by 1
