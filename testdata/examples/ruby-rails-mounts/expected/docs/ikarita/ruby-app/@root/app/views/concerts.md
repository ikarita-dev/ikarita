---
type: Part
title: "templates app/views/concerts"
description: "Templates: files `2 .erb`."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [templates `app/views`](../views.md) › templates `app/views/concerts`

# templates `app/views/concerts`

- Kind: templates
- Code: [`app/views/concerts/`](../../../../../../app/views/concerts/)

## What it does

- Files: `2 .erb`

## Entry points and pages

None.

## Uses

None.

## Used by

- [Rails controllers `app/controllers`](../controllers.md) · exact · 1 relation of a part inside · [`app/controllers/concerts_controller.rb:3`](../../../../../../app/controllers/concerts_controller.rb#L3)

## Addresses to check

- `index.html.erb`: `/`, `/concerts`
- `show.html.erb`: `/concerts/:id`

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  ruby_app___Aroot__app__views__concerts["templates concerts"]:::this
  ruby_app___Aroot__app__controllers --> ruby_app___Aroot__app__views__concerts
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
