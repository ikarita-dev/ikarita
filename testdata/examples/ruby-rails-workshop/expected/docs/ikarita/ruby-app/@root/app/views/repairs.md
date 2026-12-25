---
type: Part
title: "templates app/views/repairs"
description: "Templates: files `7 .erb`."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [templates `app/views`](../views.md) › templates `app/views/repairs`

# templates `app/views/repairs`

- Kind: templates
- Code: [`app/views/repairs/`](../../../../../../app/views/repairs/)

## What it does

- Files: `7 .erb`

## Entry points and pages

None.

## Uses

- [browser code `app/javascript`](../javascript.md) · exact · 1 relation of a part inside · [`app/views/repairs/_form.html.erb:9`](../../../../../../app/views/repairs/_form.html.erb#L9)
- [templates `app/views/layouts`](layouts.md) · exact · includes `layouts/application.html.erb` · [`app/views/repairs/edit.html.erb`](../../../../../../app/views/repairs/edit.html.erb)
- [templates `app/views/shared`](shared.md) · exact · includes `shared/_errors.html.erb` · [`app/views/repairs/_form.html.erb:2`](../../../../../../app/views/repairs/_form.html.erb#L2)

Indirect: 2 more parts, through the parts above.

## Used by

- [Rails controllers `app/controllers`](../controllers.md) · exact · 1 relation of a part inside · [`app/controllers/repairs_controller.rb:5`](../../../../../../app/controllers/repairs_controller.rb#L5)
- [templates `app/views/bikes`](bikes.md) · exact · includes `repairs/_repair.html.erb` · [`app/views/bikes/show.html.erb:8`](../../../../../../app/views/bikes/show.html.erb#L8)

## Addresses to check

- `_fitted_part.html.erb`: `/repairs`, `/repairs/:id`, `/repairs/:id/edit`, `/repairs/new`
- `_form.html.erb`: `/repairs`, `/repairs/:id`, `/repairs/:id/edit`, `/repairs/new`
- `_repair.html.erb`: `/`, `/bikes/:id`, `/repairs`
- `edit.html.erb`: `/repairs/:id`, `/repairs/:id/edit`
- `index.html.erb`: `/`, `/repairs`
- `new.html.erb`: `/repairs`, `/repairs/new`
- `show.html.erb`: `/repairs/:id`

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__javascript["browser code javascript"]:::outside
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  ruby_app___Aroot__app__views__bikes["templates bikes"]
  ruby_app___Aroot__app__views__layouts["templates layouts"]
  ruby_app___Aroot__app__views__repairs["templates repairs"]:::this
  ruby_app___Aroot__app__views__shared["templates shared"]
  ruby_app___Aroot__app__controllers --> ruby_app___Aroot__app__views__repairs
  ruby_app___Aroot__app__views__bikes --> ruby_app___Aroot__app__views__repairs
  ruby_app___Aroot__app__views__repairs --> ruby_app___Aroot__app__javascript
  ruby_app___Aroot__app__views__repairs --> ruby_app___Aroot__app__views__layouts
  ruby_app___Aroot__app__views__repairs --> ruby_app___Aroot__app__views__shared
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
