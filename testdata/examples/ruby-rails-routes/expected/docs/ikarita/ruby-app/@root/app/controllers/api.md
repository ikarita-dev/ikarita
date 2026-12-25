---
type: Part
title: "folder app/controllers/api"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails controllers `app/controllers`](../controllers.md) › folder `app/controllers/api`

# folder `app/controllers/api`

- Kind: folder
- Code: [`app/controllers/api/v1/visits_controller.rb`](../../../../../../app/controllers/api/v1/visits_controller.rb)

## What it does

No description yet.

## Entry points and pages

- REST `GET /api/v1/visits` · [Ruby file `app/controllers/api/v1/visits_controller.rb`](api/v1/visits_controller~2erb.md) · [`app/controllers/api/v1/visits_controller.rb:5`](../../../../../../app/controllers/api/v1/visits_controller.rb#L5)
- REST `GET /api/v1/visits/:id` · [Ruby file `app/controllers/api/v1/visits_controller.rb`](api/v1/visits_controller~2erb.md) · [`app/controllers/api/v1/visits_controller.rb:7`](../../../../../../app/controllers/api/v1/visits_controller.rb#L7)

## Uses

None.

## Used by

- [settings `config`](../../config.md) · exact · 1 relation of a part inside · [`config/routes/api.rb:3`](../../../../../../config/routes/api.rb#L3)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  ruby_app___Aroot__app__controllers__api["folder api"]:::this
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers__api
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  subgraph ruby_app___Aroot__app__controllers__api ["folder api"]
    ruby_app___Aroot__app__controllers__api__v1["folder v1"]
  end
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers__api__v1
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `app/controllers/api/v1`](api/v1.md) · No description yet. · uses 0, used by 1
