---
type: Part
title: "templates app/views"
description: "Templates: files `1 .erb`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `.`](../../@root.md) › [folder `app`](../app.md) › templates `app/views`

# templates `app/views`

- Kind: templates
- Code: [`app/views/`](../../../../../app/views/)

## What it does

- Files: `1 .erb`
- Folders: `orders`

## Entry points and pages

None.

## Uses

None.

## Used by

- [Rails controllers `app/controllers`](controllers.md) · exact · 1 relation of a part inside · [`app/controllers/orders_controller.rb:3`](../../../../../app/controllers/orders_controller.rb#L3)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]
  ruby_app___Aroot__app__views["templates views"]:::this
  ruby_app___Aroot__app__controllers --> ruby_app___Aroot__app__views
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  subgraph ruby_app___Aroot__app__views ["templates views"]
    ruby_app___Aroot__app__views__orders["templates orders"]
  end
  ruby_app___Aroot__app__controllers --> ruby_app___Aroot__app__views__orders
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [templates `app/views/orders`](views/orders.md) · Templates: files `1 .erb`. · uses 0, used by 1
