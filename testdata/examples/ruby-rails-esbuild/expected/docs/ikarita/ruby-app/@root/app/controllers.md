---
type: Part
title: "Rails controllers app/controllers"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `.`](../../@root.md) › [folder `app`](../app.md) › Rails controllers `app/controllers`

# Rails controllers `app/controllers`

- Kind: Rails controllers
- Code: [`app/controllers/application_controller.rb`](../../../../../app/controllers/application_controller.rb)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [Rails models `app/models`](models.md) · approximate · 1 relation of a part inside · [`app/controllers/calls_controller.rb:3`](../../../../../app/controllers/calls_controller.rb#L3)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::this
  ruby_app___Aroot__app__models["Rails models models"]
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  ruby_app___Aroot__app__models["Rails models models"]:::outside
  subgraph ruby_app___Aroot__app__controllers ["Rails controllers controllers"]
    ruby_app___Aroot__app__controllers__application_Ucontroller_T2erb["Ruby file application_controller.rb"]
    ruby_app___Aroot__app__controllers__calls_Ucontroller_T2erb["Ruby file calls_controller.rb"]
  end
  ruby_app___Aroot__app__controllers__calls_Ucontroller_T2erb -.-> ruby_app___Aroot__app__models
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `app/controllers/application_controller.rb`](controllers/application_controller~2erb.md) · No description in the code. · uses 0, used by 0
- [Ruby file `app/controllers/calls_controller.rb`](controllers/calls_controller~2erb.md) · Starts and lists the calls. · uses 1, used by 0
