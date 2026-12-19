---
type: Part
title: "folder app"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Rails app `.`](../@root.md) › folder `app`

# folder `app`

- Kind: folder
- Code: [`app/controllers/application_controller.rb`](../../../../app/controllers/application_controller.rb)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [Node.js program `trip-planner-agent`](trip~2dplanner~2dagent.md) · approximate · 1 relation of a part inside · [`app/services/planner_client.rb:3`](../../../../app/services/planner_client.rb#L3)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__trip_T2dplanner_T2dagent["Node.js program trip-planner-agent"]
  ruby_app___Aroot__app["folder app"]:::this
  ruby_app___Aroot__app -.-> ruby_app___Aroot__trip_T2dplanner_T2dagent
  classDef this stroke-width:3px
```

## Inside

This part has 4 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  ruby_app___Aroot__trip_T2dplanner_T2dagent["Node.js program trip-planner-agent"]:::outside
  subgraph ruby_app___Aroot__app ["folder app"]
    ruby_app___Aroot__app__javascript["browser code javascript"]
    ruby_app___Aroot__app__controllers["Rails controllers controllers"]
    ruby_app___Aroot__app__models["Rails models models"]
    ruby_app___Aroot__app__services["folder services"]
  end
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__services -.-> ruby_app___Aroot__trip_T2dplanner_T2dagent
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [browser code `app/javascript`](app/javascript.md) · No description in the code. · uses 0, used by 0
- [Rails controllers `app/controllers`](app/controllers.md) · No description in the code. · uses 1, used by 0
- [folder `app/services`](app/services.md) · No description in the code. · uses 1, used by 0

### Row 2

- [Rails models `app/models`](app/models.md) · No description in the code. · uses 0, used by 1
