---
type: Part
title: "Rails controllers app/controllers"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `.`](../../@root.md) › [folder `app`](../app.md) › Rails controllers `app/controllers`

# Rails controllers `app/controllers`

- Kind: Rails controllers
- Code: [`app/controllers/application_controller.rb`](../../../../../app/controllers/application_controller.rb)

## What it does

No description yet.

## Entry points and pages

- REST `GET /` · [Ruby file `app/controllers/concerts_controller.rb`](controllers/concerts_controller~2erb.md) · [`app/controllers/concerts_controller.rb:3`](../../../../../app/controllers/concerts_controller.rb#L3)
- REST `GET /concerts` · [Ruby file `app/controllers/concerts_controller.rb`](controllers/concerts_controller~2erb.md) · [`app/controllers/concerts_controller.rb:3`](../../../../../app/controllers/concerts_controller.rb#L3)
- REST `GET /concerts/:id` · [Ruby file `app/controllers/concerts_controller.rb`](controllers/concerts_controller~2erb.md) · [`app/controllers/concerts_controller.rb:7`](../../../../../app/controllers/concerts_controller.rb#L7)
- REST `POST /concerts` · [Ruby file `app/controllers/concerts_controller.rb`](controllers/concerts_controller~2erb.md) · [`app/controllers/concerts_controller.rb:11`](../../../../../app/controllers/concerts_controller.rb#L11)
- Page `concerts/index.html.erb` · [Ruby file `app/controllers/concerts_controller.rb`](controllers/concerts_controller~2erb.md) · [`app/views/concerts/index.html.erb`](../../../../../app/views/concerts/index.html.erb)
- Page `concerts/show.html.erb` · [Ruby file `app/controllers/concerts_controller.rb`](controllers/concerts_controller~2erb.md) · [`app/views/concerts/show.html.erb`](../../../../../app/views/concerts/show.html.erb)

## Uses

- [Rails models `app/models`](models.md) · approximate · 1 relation of a part inside · [`app/controllers/concerts_controller.rb:4`](../../../../../app/controllers/concerts_controller.rb#L4)
- [folder `app/services`](services.md) · approximate · 1 relation of a part inside · [`app/controllers/concerts_controller.rb:12`](../../../../../app/controllers/concerts_controller.rb#L12)
- [templates `app/views`](views.md) · exact · 1 relation of a part inside · [`app/controllers/concerts_controller.rb:3`](../../../../../app/controllers/concerts_controller.rb#L3)

Indirect: 2 more parts, through the parts above.

## Used by

- [settings `config`](../config.md) · exact · 1 relation of a part inside · [`config/routes.rb:2`](../../../../../config/routes.rb#L2)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::this
  ruby_app___Aroot__app__models["Rails models models"]
  ruby_app___Aroot__app__services["folder services"]
  ruby_app___Aroot__app__views["templates views"]
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__services
  ruby_app___Aroot__app__controllers --> ruby_app___Aroot__app__views
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 4 related parts outside and 4 relations.

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  ruby_app___Aroot__app__models["Rails models models"]:::outside
  ruby_app___Aroot__app__services["folder services"]:::outside
  ruby_app___Aroot__app__views["templates views"]:::outside
  subgraph ruby_app___Aroot__app__controllers ["Rails controllers controllers"]
    ruby_app___Aroot__app__controllers__application_Ucontroller_T2erb["Ruby file application_controller.rb"]
    ruby_app___Aroot__app__controllers__concerts_Ucontroller_T2erb["Ruby file concerts_controller.rb"]
  end
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers__concerts_Ucontroller_T2erb
  ruby_app___Aroot__app__controllers__concerts_Ucontroller_T2erb -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__controllers__concerts_Ucontroller_T2erb -.-> ruby_app___Aroot__app__services
  ruby_app___Aroot__app__controllers__concerts_Ucontroller_T2erb --> ruby_app___Aroot__app__views
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `app/controllers/application_controller.rb`](controllers/application_controller~2erb.md) · No description yet. · uses 0, used by 0
- [Ruby file `app/controllers/concerts_controller.rb`](controllers/concerts_controller~2erb.md) · The concerts: the list, one concert, and a new ticket. · uses 3, used by 1
