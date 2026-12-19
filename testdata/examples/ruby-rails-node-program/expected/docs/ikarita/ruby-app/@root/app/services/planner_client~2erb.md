---
type: Part
title: "Ruby file app/services/planner_client.rb"
description: "Asks the planning assistant for the stops of a trip."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [folder `app/services`](../services.md) › Ruby file `app/services/planner_client.rb`

# Ruby file `app/services/planner_client.rb`

- Kind: Ruby file
- Code: [`app/services/planner_client.rb`](../../../../../../app/services/planner_client.rb)

## What it does

> Asks the planning assistant for the stops of a trip.

## Entry points and pages

None.

## Uses

- [Node.js program `trip-planner-agent`](../../trip~2dplanner~2dagent.md) · approximate · address `PLANNER_URL, default http://127.0.0.1:4100` · [`app/services/planner_client.rb:3`](../../../../../../app/services/planner_client.rb#L3)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__trip_T2dplanner_T2dagent["Node.js program trip-planner-agent"]:::outside
  ruby_app___Aroot__app__services__planner_Uclient_T2erb["Ruby file planner_client.rb"]:::this
  ruby_app___Aroot__app__services__planner_Uclient_T2erb -.-> ruby_app___Aroot__trip_T2dplanner_T2dagent
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
