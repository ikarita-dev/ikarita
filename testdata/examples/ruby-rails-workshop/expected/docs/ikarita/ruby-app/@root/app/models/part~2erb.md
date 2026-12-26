---
type: Part
title: "Ruby file app/models/part.rb"
description: "A part in the stock, with its price."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails models `app/models`](../models.md) › Ruby file `app/models/part.rb`

# Ruby file `app/models/part.rb`

- Kind: Ruby file
- Code: [`app/models/part.rb`](../../../../../../app/models/part.rb)
- Base class: `ApplicationRecord`

## What it does

> A part in the stock, with its price.

## Entry points and pages

None.

## Uses

- [Ruby file `app/models/fitted_part.rb`](fitted_part~2erb.md) · approximate · `has_many :fitted_parts` · [`app/models/part.rb:3`](../../../../../../app/models/part.rb#L3)

Indirect: 5 more parts, through the parts above.

## Used by

- [Ruby file `app/models/fitted_part.rb`](fitted_part~2erb.md) · approximate · `belongs_to :part` · [`app/models/fitted_part.rb:4`](../../../../../../app/models/fitted_part.rb#L4)
- [Ruby file `app/models/repair.rb`](repair~2erb.md) · approximate · `has_many :parts` · [`app/models/repair.rb:8`](../../../../../../app/models/repair.rb#L8)
- [Rails controllers `app/controllers`](../controllers.md) · approximate · 1 relation of a part inside · [`app/controllers/parts_controller.rb:6`](../../../../../../app/controllers/parts_controller.rb#L6)

Indirect: 5 more parts, through the parts above.

## Addresses to check

- `/parts`, `/parts/:id`, `/parts/:id/edit`, `/parts/new`, `/repairs`, `/repairs/:id`, `/repairs/:id/edit`, `/repairs/:id/finish`, `/repairs/new`, approximate: `/repairs/:repair_id/invoice`

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__models__fitted_Upart_T2erb["Ruby file fitted_part.rb"]
  ruby_app___Aroot__app__models__part_T2erb["Ruby file part.rb"]:::this
  ruby_app___Aroot__app__models__repair_T2erb["Ruby file repair.rb"]
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  ruby_app___Aroot__app__models__fitted_Upart_T2erb -.-> ruby_app___Aroot__app__models__part_T2erb
  ruby_app___Aroot__app__models__part_T2erb -.-> ruby_app___Aroot__app__models__fitted_Upart_T2erb
  ruby_app___Aroot__app__models__repair_T2erb -.-> ruby_app___Aroot__app__models__part_T2erb
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models__part_T2erb
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
