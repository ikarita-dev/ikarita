---
type: Part
title: "Rails controllers app/controllers"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `.`](../../@root.md) › [folder `app`](../app.md) › Rails controllers `app/controllers`

# Rails controllers `app/controllers`

- Kind: Rails controllers
- Code: [`app/controllers/api/readings_controller.rb`](../../../../../app/controllers/api/readings_controller.rb)

## What it does

No description yet.

## Entry points and pages

- REST `GET /plants` · [Ruby file `app/controllers/plants_controller.rb`](controllers/plants_controller~2erb.md) · [`app/controllers/plants_controller.rb:3`](../../../../../app/controllers/plants_controller.rb#L3)
- REST `GET /plants/:id` · [Ruby file `app/controllers/plants_controller.rb`](controllers/plants_controller~2erb.md) · [`app/controllers/plants_controller.rb:7`](../../../../../app/controllers/plants_controller.rb#L7)
- REST `POST /api/readings` · [Ruby file `app/controllers/api/readings_controller.rb`](controllers/api/readings_controller~2erb.md) · [`app/controllers/api/readings_controller.rb:4`](../../../../../app/controllers/api/readings_controller.rb#L4)

## Uses

- [Rails models `app/models`](models.md) · approximate · 2 relations of parts inside · [`app/controllers/api/readings_controller.rb:5`](../../../../../app/controllers/api/readings_controller.rb#L5)

## Used by

- [settings `config`](../config.md) · exact · 2 relations of parts inside · [`config/routes.rb:4`](../../../../../config/routes.rb#L4)
- [browser code `app/javascript`](javascript.md) · approximate · 2 relations of parts inside · [`app/javascript/controllers/reading_controller.js:4`](../../../../../app/javascript/controllers/reading_controller.js#L4)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  ruby_app___Aroot__app__javascript["browser code javascript"]
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::this
  ruby_app___Aroot__app__models["Rails models models"]
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers
  ruby_app___Aroot__app__javascript -.-> ruby_app___Aroot__app__controllers
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 3 parts inside, 3 related parts outside and 6 relations.

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  ruby_app___Aroot__app__javascript["browser code javascript"]:::outside
  ruby_app___Aroot__app__models["Rails models models"]:::outside
  subgraph ruby_app___Aroot__app__controllers ["Rails controllers controllers"]
    ruby_app___Aroot__app__controllers__application_Ucontroller_T2erb["Ruby file application_controller.rb"]
    ruby_app___Aroot__app__controllers__plants_Ucontroller_T2erb["Ruby file plants_controller.rb"]
    ruby_app___Aroot__app__controllers__api["folder api"]
  end
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers__plants_Ucontroller_T2erb
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers__api
  ruby_app___Aroot__app__javascript -.-> ruby_app___Aroot__app__controllers__plants_Ucontroller_T2erb
  ruby_app___Aroot__app__javascript -.-> ruby_app___Aroot__app__controllers__api
  ruby_app___Aroot__app__controllers__plants_Ucontroller_T2erb -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__controllers__api -.-> ruby_app___Aroot__app__models
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `app/controllers/application_controller.rb`](controllers/application_controller~2erb.md) · No description yet. · uses 0, used by 0
- [Ruby file `app/controllers/plants_controller.rb`](controllers/plants_controller~2erb.md) · Shows the plants of the greenhouse. · uses 1, used by 2
- [folder `app/controllers/api`](controllers/api.md) · No description yet. · uses 1, used by 2
