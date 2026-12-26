---
type: Part
title: "Ruby file app/models/fitted_part.rb"
description: "The number of one part that a repair uses."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails models `app/models`](../models.md) › Ruby file `app/models/fitted_part.rb`

# Ruby file `app/models/fitted_part.rb`

- Kind: Ruby file
- Code: [`app/models/fitted_part.rb`](../../../../../../app/models/fitted_part.rb)
- Base class: `ApplicationRecord`

## What it does

> The number of one part that a repair uses.

## Entry points and pages

None.

## Uses

- [Ruby file `app/models/part.rb`](part~2erb.md) · approximate · `belongs_to :part` · [`app/models/fitted_part.rb:4`](../../../../../../app/models/fitted_part.rb#L4)
- [Ruby file `app/models/repair.rb`](repair~2erb.md) · approximate · `belongs_to :repair` · [`app/models/fitted_part.rb:3`](../../../../../../app/models/fitted_part.rb#L3)

Indirect: 4 more parts, through the parts above.

## Used by

- [Ruby file `app/models/part.rb`](part~2erb.md) · approximate · `has_many :fitted_parts` · [`app/models/part.rb:3`](../../../../../../app/models/part.rb#L3)
- [Ruby file `app/models/repair.rb`](repair~2erb.md) · approximate · `has_many :fitted_parts` · [`app/models/repair.rb:7`](../../../../../../app/models/repair.rb#L7)

Indirect: 6 more parts, through the parts above.

## Addresses to check

- `/repairs`, `/repairs/:id`, `/repairs/:id/edit`, `/repairs/:id/finish`, `/repairs/new`, approximate: `/repairs/:repair_id/invoice`

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__models__fitted_Upart_T2erb["Ruby file fitted_part.rb"]:::this
  ruby_app___Aroot__app__models__part_T2erb["Ruby file part.rb"]
  ruby_app___Aroot__app__models__repair_T2erb["Ruby file repair.rb"]
  ruby_app___Aroot__app__models__fitted_Upart_T2erb -.-> ruby_app___Aroot__app__models__part_T2erb
  ruby_app___Aroot__app__models__fitted_Upart_T2erb -.-> ruby_app___Aroot__app__models__repair_T2erb
  ruby_app___Aroot__app__models__part_T2erb -.-> ruby_app___Aroot__app__models__fitted_Upart_T2erb
  ruby_app___Aroot__app__models__repair_T2erb -.-> ruby_app___Aroot__app__models__fitted_Upart_T2erb
  classDef this stroke-width:3px
```
