---
type: Part
title: "templates app/views/customers"
description: "Templates: files `5 .erb`."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [templates `app/views`](../views.md) › templates `app/views/customers`

# templates `app/views/customers`

- Kind: templates
- Code: [`app/views/customers/`](../../../../../../app/views/customers/)

## What it does

- Files: `5 .erb`

## Entry points and pages

None.

## Uses

- [browser code `app/javascript`](../javascript.md) · exact · 1 relation of a part inside · [`app/views/customers/index.html.erb:5`](../../../../../../app/views/customers/index.html.erb#L5)
- [templates `app/views/layouts`](layouts.md) · exact · includes `layouts/application.html.erb` · [`app/views/customers/edit.html.erb`](../../../../../../app/views/customers/edit.html.erb)
- [templates `app/views/shared`](shared.md) · exact · includes `shared/_errors.html.erb` · [`app/views/customers/_form.html.erb:2`](../../../../../../app/views/customers/_form.html.erb#L2)

Indirect: 2 more parts, through the parts above.

## Used by

- [Rails controllers `app/controllers`](../controllers.md) · exact · 1 relation of a part inside · [`app/controllers/customers_controller.rb:5`](../../../../../../app/controllers/customers_controller.rb#L5)

## Addresses to check

- `_form.html.erb`: `/customers`, `/customers/:id`, `/customers/:id/edit`, `/customers/new`
- `edit.html.erb`: `/customers/:id`, `/customers/:id/edit`
- `index.html.erb`: `/customers`
- `new.html.erb`: `/customers`, `/customers/new`
- `show.html.erb`: `/customers/:id`

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__javascript["browser code javascript"]:::outside
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  ruby_app___Aroot__app__views__customers["templates customers"]:::this
  ruby_app___Aroot__app__views__layouts["templates layouts"]
  ruby_app___Aroot__app__views__shared["templates shared"]
  ruby_app___Aroot__app__controllers --> ruby_app___Aroot__app__views__customers
  ruby_app___Aroot__app__views__customers --> ruby_app___Aroot__app__javascript
  ruby_app___Aroot__app__views__customers --> ruby_app___Aroot__app__views__layouts
  ruby_app___Aroot__app__views__customers --> ruby_app___Aroot__app__views__shared
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
