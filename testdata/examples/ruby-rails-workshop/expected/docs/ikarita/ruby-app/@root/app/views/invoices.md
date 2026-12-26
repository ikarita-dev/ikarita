---
type: Part
title: "templates app/views/invoices"
description: "Templates: files `2 .erb`."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [templates `app/views`](../views.md) › templates `app/views/invoices`

# templates `app/views/invoices`

- Kind: templates
- Code: [`app/views/invoices/`](../../../../../../app/views/invoices/)

## What it does

- Files: `2 .erb`

## Entry points and pages

None.

## Uses

- [templates `app/views/layouts`](layouts.md) · exact · includes `layouts/application.html.erb` · [`app/views/invoices/index.html.erb`](../../../../../../app/views/invoices/index.html.erb)

Indirect: 4 more parts, through the parts above.

## Used by

- [Rails controllers `app/controllers`](../controllers.md) · exact · 1 relation of a part inside · [`app/controllers/invoices_controller.rb:5`](../../../../../../app/controllers/invoices_controller.rb#L5)

## Addresses to check

- `index.html.erb`: `/invoices`
- `show.html.erb`: `/invoices/:id`

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  ruby_app___Aroot__app__views__invoices["templates invoices"]:::this
  ruby_app___Aroot__app__views__layouts["templates layouts"]
  ruby_app___Aroot__app__controllers --> ruby_app___Aroot__app__views__invoices
  ruby_app___Aroot__app__views__invoices --> ruby_app___Aroot__app__views__layouts
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
