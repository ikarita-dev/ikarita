---
type: Part
title: "Ruby file app/models/mechanic.rb"
description: "A person of the staff who signs in and repairs bikes."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails models `app/models`](../models.md) › Ruby file `app/models/mechanic.rb`

# Ruby file `app/models/mechanic.rb`

- Kind: Ruby file
- Code: [`app/models/mechanic.rb`](../../../../../../app/models/mechanic.rb)
- Base class: `ApplicationRecord`

## What it does

> A person of the staff who signs in and repairs bikes.

## Entry points and pages

None.

## Uses

- [Ruby file `app/models/repair.rb`](repair~2erb.md) · approximate · `has_many :repairs` · [`app/models/mechanic.rb:4`](../../../../../../app/models/mechanic.rb#L4)

Indirect: 5 more parts, through the parts above.

## Used by

- [Ruby file `app/models/repair.rb`](repair~2erb.md) · approximate · `belongs_to :mechanic` · [`app/models/repair.rb:6`](../../../../../../app/models/repair.rb#L6)
- [Rails controllers `app/controllers`](../controllers.md) · approximate · 2 relations of parts inside · [`app/controllers/application_controller.rb:10`](../../../../../../app/controllers/application_controller.rb#L10)

Indirect: 6 more parts, through the parts above.

## Addresses to check

- More than 16 routes

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__models__mechanic_T2erb["Ruby file mechanic.rb"]:::this
  ruby_app___Aroot__app__models__repair_T2erb["Ruby file repair.rb"]
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  ruby_app___Aroot__app__models__mechanic_T2erb -.-> ruby_app___Aroot__app__models__repair_T2erb
  ruby_app___Aroot__app__models__repair_T2erb -.-> ruby_app___Aroot__app__models__mechanic_T2erb
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models__mechanic_T2erb
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
