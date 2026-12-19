---
type: Part
title: "Rails models app/models"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `.`](../../@root.md) › [folder `app`](../app.md) › Rails models `app/models`

# Rails models `app/models`

- Kind: Rails models
- Code: [`app/models/application_record.rb`](../../../../../app/models/application_record.rb)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Rails controllers `app/controllers`](controllers.md) · approximate · 2 relations of parts inside · [`app/controllers/api/readings_controller.rb:5`](../../../../../app/controllers/api/readings_controller.rb#L5)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]
  ruby_app___Aroot__app__models["Rails models models"]:::this
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  subgraph ruby_app___Aroot__app__models ["Rails models models"]
    ruby_app___Aroot__app__models__application_Urecord_T2erb["Ruby file application_record.rb"]
    ruby_app___Aroot__app__models__plant_T2erb["Ruby file plant.rb"]
  end
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models__plant_T2erb
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `app/models/application_record.rb`](models/application_record~2erb.md) · No description in the code. · uses 0, used by 0
- [Ruby file `app/models/plant.rb`](models/plant~2erb.md) · A plant of the greenhouse, with its last reading. · uses 0, used by 1
