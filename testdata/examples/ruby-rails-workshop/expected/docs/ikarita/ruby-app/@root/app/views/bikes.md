---
type: Part
title: "templates app/views/bikes"
description: "Templates: files `5 .erb`."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [templates `app/views`](../views.md) › templates `app/views/bikes`

# templates `app/views/bikes`

- Kind: templates
- Code: [`app/views/bikes/`](../../../../../../app/views/bikes/)

## What it does

- Files: `5 .erb`

## Entry points and pages

None.

## Uses

- [templates `app/views/layouts`](layouts.md) · exact · includes `layouts/application.html.erb` · [`app/views/bikes/edit.html.erb`](../../../../../../app/views/bikes/edit.html.erb)
- [templates `app/views/repairs`](repairs.md) · exact · includes `repairs/_repair.html.erb` · [`app/views/bikes/show.html.erb:8`](../../../../../../app/views/bikes/show.html.erb#L8)
- [templates `app/views/shared`](shared.md) · exact · includes `shared/_errors.html.erb` · [`app/views/bikes/_form.html.erb:2`](../../../../../../app/views/bikes/_form.html.erb#L2)

Indirect: 3 more parts, through the parts above.

## Used by

- [Rails controllers `app/controllers`](../controllers.md) · exact · 1 relation of a part inside · [`app/controllers/bikes_controller.rb:5`](../../../../../../app/controllers/bikes_controller.rb#L5)

## Addresses to check

- `_form.html.erb`: `/bikes/:id`, `/bikes/:id/edit`, `/customers/:customer_id/bikes`, `/customers/:customer_id/bikes/new`
- `edit.html.erb`: `/bikes/:id`, `/bikes/:id/edit`
- `index.html.erb`: `/bikes`
- `new.html.erb`: `/customers/:customer_id/bikes`, `/customers/:customer_id/bikes/new`
- `show.html.erb`: `/bikes/:id`

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  ruby_app___Aroot__app__views__bikes["templates bikes"]:::this
  ruby_app___Aroot__app__views__layouts["templates layouts"]
  ruby_app___Aroot__app__views__repairs["templates repairs"]
  ruby_app___Aroot__app__views__shared["templates shared"]
  ruby_app___Aroot__app__controllers --> ruby_app___Aroot__app__views__bikes
  ruby_app___Aroot__app__views__bikes --> ruby_app___Aroot__app__views__layouts
  ruby_app___Aroot__app__views__bikes --> ruby_app___Aroot__app__views__repairs
  ruby_app___Aroot__app__views__bikes --> ruby_app___Aroot__app__views__shared
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
