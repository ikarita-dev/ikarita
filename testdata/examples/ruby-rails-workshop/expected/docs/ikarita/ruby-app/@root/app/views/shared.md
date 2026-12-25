---
type: Part
title: "templates app/views/shared"
description: "Templates: files `3 .erb`."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [templates `app/views`](../views.md) › templates `app/views/shared`

# templates `app/views/shared`

- Kind: templates
- Code: [`app/views/shared/`](../../../../../../app/views/shared/)

## What it does

- Files: `3 .erb`

## Entry points and pages

None.

## Uses

None.

## Used by

- [templates `app/views/bikes`](bikes.md) · exact · includes `shared/_errors.html.erb` · [`app/views/bikes/_form.html.erb:2`](../../../../../../app/views/bikes/_form.html.erb#L2)
- [templates `app/views/customers`](customers.md) · exact · includes `shared/_errors.html.erb` · [`app/views/customers/_form.html.erb:2`](../../../../../../app/views/customers/_form.html.erb#L2)
- [templates `app/views/layouts`](layouts.md) · exact · includes `shared/_navigation.html.erb` · [`app/views/layouts/application.html.erb:13`](../../../../../../app/views/layouts/application.html.erb#L13)
- [templates `app/views/parts`](parts.md) · exact · includes `shared/_errors.html.erb` · [`app/views/parts/_form.html.erb:2`](../../../../../../app/views/parts/_form.html.erb#L2)
- [templates `app/views/repairs`](repairs.md) · exact · includes `shared/_errors.html.erb` · [`app/views/repairs/_form.html.erb:2`](../../../../../../app/views/repairs/_form.html.erb#L2)

Indirect: 6 more parts, through the parts above.

## Addresses to check

- `_errors.html.erb`: `/bikes/:id`, `/bikes/:id/edit`, `/customers`, `/customers/:customer_id/bikes`, `/customers/:customer_id/bikes/new`, `/customers/:id`, `/customers/:id/edit`, `/customers/new`, `/parts`, `/parts/:id`, `/parts/:id/edit`, `/parts/new`, `/repairs`, `/repairs/:id`, `/repairs/:id/edit`, `/repairs/new`
- `_messages.html.erb`: More than 16 routes
- `_navigation.html.erb`: More than 16 routes

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__views__bikes["templates bikes"]
  ruby_app___Aroot__app__views__customers["templates customers"]
  ruby_app___Aroot__app__views__layouts["templates layouts"]
  ruby_app___Aroot__app__views__parts["templates parts"]
  ruby_app___Aroot__app__views__repairs["templates repairs"]
  ruby_app___Aroot__app__views__shared["templates shared"]:::this
  ruby_app___Aroot__app__views__bikes --> ruby_app___Aroot__app__views__shared
  ruby_app___Aroot__app__views__customers --> ruby_app___Aroot__app__views__shared
  ruby_app___Aroot__app__views__layouts --> ruby_app___Aroot__app__views__shared
  ruby_app___Aroot__app__views__parts --> ruby_app___Aroot__app__views__shared
  ruby_app___Aroot__app__views__repairs --> ruby_app___Aroot__app__views__shared
  classDef this stroke-width:3px
```
