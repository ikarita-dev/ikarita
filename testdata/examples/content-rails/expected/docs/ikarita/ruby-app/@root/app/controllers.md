---
type: Part
title: "Rails controllers app/controllers"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `.`](../../@root.md) › [folder `app`](../app.md) › Rails controllers `app/controllers`

# Rails controllers `app/controllers`

- Kind: Rails controllers
- Code: [`app/controllers/faqs_controller.rb`](../../../../../app/controllers/faqs_controller.rb)

## What it does

No description in the code.

## Entry points and pages

- REST `GET /faqs` · [Ruby file `app/controllers/faqs_controller.rb`](controllers/faqs_controller~2erb.md) · [`app/controllers/faqs_controller.rb:3`](../../../../../app/controllers/faqs_controller.rb#L3)

## Uses

- [Rails models `app/models`](models.md) · approximate · 1 relation of a part inside · [`app/controllers/faqs_controller.rb:4`](../../../../../app/controllers/faqs_controller.rb#L4)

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

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  ruby_app___Aroot__app__models["Rails models models"]:::outside
  subgraph ruby_app___Aroot__app__controllers ["Rails controllers controllers"]
    ruby_app___Aroot__app__controllers__faqs_Ucontroller_T2erb["Ruby file faqs_controller.rb"]
  end
  ruby_app___Aroot__app__controllers__faqs_Ucontroller_T2erb -.-> ruby_app___Aroot__app__models
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `app/controllers/faqs_controller.rb`](controllers/faqs_controller~2erb.md) · Shows the questions and their answers. · uses 1, used by 0
