---
type: Part
title: "folder app/services"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `.`](../../@root.md) › [folder `app`](../app.md) › folder `app/services`

# folder `app/services`

- Kind: folder
- Code: [`app/services/planner_client.rb`](../../../../../app/services/planner_client.rb)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [Node.js program `trip-planner-agent`](../trip~2dplanner~2dagent.md) · approximate · 1 relation of a part inside · [`app/services/planner_client.rb:3`](../../../../../app/services/planner_client.rb#L3)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__trip_T2dplanner_T2dagent["Node.js program trip-planner-agent"]:::outside
  ruby_app___Aroot__app__services["folder services"]:::this
  ruby_app___Aroot__app__services -.-> ruby_app___Aroot__trip_T2dplanner_T2dagent
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  ruby_app___Aroot__trip_T2dplanner_T2dagent["Node.js program trip-planner-agent"]:::outside
  subgraph ruby_app___Aroot__app__services ["folder services"]
    ruby_app___Aroot__app__services__planner_Uclient_T2erb["Ruby file planner_client.rb"]
  end
  ruby_app___Aroot__app__services__planner_Uclient_T2erb -.-> ruby_app___Aroot__trip_T2dplanner_T2dagent
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `app/services/planner_client.rb`](services/planner_client~2erb.md) · Asks the planning assistant for the stops of a trip. · uses 1, used by 0
