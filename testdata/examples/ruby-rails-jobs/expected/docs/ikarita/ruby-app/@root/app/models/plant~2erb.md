---
type: Part
title: "Ruby file app/models/plant.rb"
description: "A plant of the greenhouse, with its last reading."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails models `app/models`](../models.md) › Ruby file `app/models/plant.rb`

# Ruby file `app/models/plant.rb`

- Kind: Ruby file
- Code: [`app/models/plant.rb`](../../../../../../app/models/plant.rb)
- Base class: `ApplicationRecord`

## What it does

> A plant of the greenhouse, with its last reading.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Rails controllers `app/controllers`](../controllers.md) · approximate · 2 relations of parts inside · [`app/controllers/api/readings_controller.rb:5`](../../../../../../app/controllers/api/readings_controller.rb#L5)

## Addresses to check

- `/api/readings`, `/plants`, `/plants/:id`

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__models__plant_T2erb["Ruby file plant.rb"]:::this
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models__plant_T2erb
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
