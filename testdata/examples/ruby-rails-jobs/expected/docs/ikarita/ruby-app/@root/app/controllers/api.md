---
type: Part
title: "folder app/controllers/api"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails controllers `app/controllers`](../controllers.md) › folder `app/controllers/api`

# folder `app/controllers/api`

- Kind: folder
- Code: [`app/controllers/api/readings_controller.rb`](../../../../../../app/controllers/api/readings_controller.rb)

## What it does

No description yet.

## Entry points and pages

- REST `POST /api/readings` · [Ruby file `app/controllers/api/readings_controller.rb`](api/readings_controller~2erb.md) · [`app/controllers/api/readings_controller.rb:4`](../../../../../../app/controllers/api/readings_controller.rb#L4)

## Uses

- [Rails models `app/models`](../models.md) · approximate · 1 relation of a part inside · [`app/controllers/api/readings_controller.rb:5`](../../../../../../app/controllers/api/readings_controller.rb#L5)

## Used by

- [settings `config`](../../config.md) · exact · 1 relation of a part inside · [`config/routes.rb:4`](../../../../../../config/routes.rb#L4)
- [browser code `app/javascript`](../javascript.md) · approximate · 1 relation of a part inside · [`app/javascript/controllers/reading_controller.js:4`](../../../../../../app/javascript/controllers/reading_controller.js#L4)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  ruby_app___Aroot__app__javascript["browser code javascript"]:::outside
  ruby_app___Aroot__app__controllers__api["folder api"]:::this
  ruby_app___Aroot__app__models["Rails models models"]:::outside
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers__api
  ruby_app___Aroot__app__javascript -.-> ruby_app___Aroot__app__controllers__api
  ruby_app___Aroot__app__controllers__api -.-> ruby_app___Aroot__app__models
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 3 related parts outside and 3 relations.

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  ruby_app___Aroot__app__javascript["browser code javascript"]:::outside
  ruby_app___Aroot__app__models["Rails models models"]:::outside
  subgraph ruby_app___Aroot__app__controllers__api ["folder api"]
    ruby_app___Aroot__app__controllers__api__readings_Ucontroller_T2erb["Ruby file readings_controller.rb"]
  end
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers__api__readings_Ucontroller_T2erb
  ruby_app___Aroot__app__javascript -.-> ruby_app___Aroot__app__controllers__api__readings_Ucontroller_T2erb
  ruby_app___Aroot__app__controllers__api__readings_Ucontroller_T2erb -.-> ruby_app___Aroot__app__models
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `app/controllers/api/readings_controller.rb`](api/readings_controller~2erb.md) · Takes the readings of the sensors. · uses 1, used by 2
