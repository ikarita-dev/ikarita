---
type: Part
title: "Ruby file app/models/note.rb"
description: "One note of the team."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails models `app/models`](../models.md) › Ruby file `app/models/note.rb`

# Ruby file `app/models/note.rb`

- Kind: Ruby file
- Code: [`app/models/note.rb`](../../../../../../app/models/note.rb)

## What it does

> One note of the team.

## Entry points and pages

None.

## Uses

- [SQLite database `SQLite`](../../../../data-store/database-sqlite.md) · exact · package `activerecord` · [`app/models/note.rb:2`](../../../../../../app/models/note.rb#L2)

## Used by

- [Rails controllers `app/controllers`](../controllers.md) · approximate · 1 relation of a part inside · [`app/controllers/notes_controller.rb:4`](../../../../../../app/controllers/notes_controller.rb#L4)

## Addresses to check

- `/notes`

## Neighbours

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  ruby_app___Aroot__app__models__note_T2erb["Ruby file note.rb"]:::this
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  ruby_app___Aroot__app__models__note_T2erb --> data_store__database_sqlite
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models__note_T2erb
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
