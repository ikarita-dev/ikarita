---
type: Part
title: "Ruby file app/models/concert.rb"
description: "A concert of the choir, with its poster."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails models `app/models`](../models.md) › Ruby file `app/models/concert.rb`

# Ruby file `app/models/concert.rb`

- Kind: Ruby file
- Code: [`app/models/concert.rb`](../../../../../../app/models/concert.rb)
- Base class: `ApplicationRecord`

## What it does

> A concert of the choir, with its poster.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Rails controllers `app/controllers`](../controllers.md) · approximate · 1 relation of a part inside · [`app/controllers/concerts_controller.rb:4`](../../../../../../app/controllers/concerts_controller.rb#L4)

## Addresses to check

- `/`, `/concerts`, `/concerts/:id`

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__models__concert_T2erb["Ruby file concert.rb"]:::this
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models__concert_T2erb
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
