---
type: Part
title: "Rails controllers app/controllers"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `.`](../../@root.md) › [folder `app`](../app.md) › Rails controllers `app/controllers`

# Rails controllers `app/controllers`

- Kind: Rails controllers
- Code: [`app/controllers/notes_controller.rb`](../../../../../app/controllers/notes_controller.rb)

## What it does

No description yet.

## Entry points and pages

- REST `DELETE /notes/:id` · [Ruby file `app/controllers/notes_controller.rb`](controllers/notes_controller~2erb.md) · [`app/controllers/notes_controller.rb:6`](../../../../../app/controllers/notes_controller.rb#L6)
- REST `GET /notes` · [Ruby file `app/controllers/notes_controller.rb`](controllers/notes_controller~2erb.md) · [`app/controllers/notes_controller.rb:4`](../../../../../app/controllers/notes_controller.rb#L4)

## Uses

- [Rails models `app/models`](models.md) · approximate · 1 relation of a part inside · [`app/controllers/notes_controller.rb:4`](../../../../../app/controllers/notes_controller.rb#L4)

Indirect: 1 more part, through the parts above.

## Used by

- [settings `config`](../config.md) · exact · 1 relation of a part inside · [`config/routes.rb:2`](../../../../../config/routes.rb#L2)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::this
  ruby_app___Aroot__app__models["Rails models models"]
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  ruby_app___Aroot__app__models["Rails models models"]:::outside
  subgraph ruby_app___Aroot__app__controllers ["Rails controllers controllers"]
    ruby_app___Aroot__app__controllers__notes_Ucontroller_T2erb["Ruby file notes_controller.rb"]
  end
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers__notes_Ucontroller_T2erb
  ruby_app___Aroot__app__controllers__notes_Ucontroller_T2erb -.-> ruby_app___Aroot__app__models
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `app/controllers/notes_controller.rb`](controllers/notes_controller~2erb.md) · Gives the notes as JSON. · uses 1, used by 1
