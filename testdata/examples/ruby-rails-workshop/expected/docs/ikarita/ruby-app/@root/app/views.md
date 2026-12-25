---
type: Part
title: "templates app/views"
description: "Templates: files `32 .erb`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `.`](../../@root.md) › [folder `app`](../app.md) › templates `app/views`

# templates `app/views`

- Kind: templates
- Code: [`app/views/`](../../../../../app/views/)

## What it does

- Files: `32 .erb`
- Folders: `bikes, customers, invoice_mailer, invoices, layouts, …`

## Entry points and pages

None.

## Uses

- [browser code `app/javascript`](javascript.md) · exact · 3 relations of parts inside · [`app/views/customers/index.html.erb:5`](../../../../../app/views/customers/index.html.erb#L5)
- [static folder `app/assets`](assets.md) · exact · 1 relation of a part inside · [`app/views/layouts/application.html.erb:9`](../../../../../app/views/layouts/application.html.erb#L9)
- [static folder `public`](../public.md) · exact · 1 relation of a part inside · [`app/views/layouts/application.html.erb:8`](../../../../../app/views/layouts/application.html.erb#L8)

## Used by

- [Rails controllers `app/controllers`](controllers.md) · exact · 6 relations of parts inside · [`app/controllers/bikes_controller.rb:5`](../../../../../app/controllers/bikes_controller.rb#L5)
- [Rails mailers `app/mailers`](mailers.md) · exact · 2 relations of parts inside · [`app/mailers/invoice_mailer.rb:3`](../../../../../app/mailers/invoice_mailer.rb#L3)

Indirect: 3 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__javascript["browser code javascript"]
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]
  ruby_app___Aroot__app__mailers["Rails mailers mailers"]
  ruby_app___Aroot__app__assets["static folder assets"]
  ruby_app___Aroot__public["static folder public"]:::outside
  ruby_app___Aroot__app__views["templates views"]:::this
  ruby_app___Aroot__app__controllers --> ruby_app___Aroot__app__views
  ruby_app___Aroot__app__mailers --> ruby_app___Aroot__app__views
  ruby_app___Aroot__app__views --> ruby_app___Aroot__app__javascript
  ruby_app___Aroot__app__views --> ruby_app___Aroot__app__assets
  ruby_app___Aroot__app__views --> ruby_app___Aroot__public
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 10 parts inside, 5 related parts outside and 27 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [templates `app/views/bikes`](views/bikes.md) · Templates: files `5 .erb`. · uses 3, used by 1
- [templates `app/views/customers`](views/customers.md) · Templates: files `5 .erb`. · uses 3, used by 1
- [templates `app/views/invoice_mailer`](views/invoice_mailer.md) · Templates: files `1 .erb`. · uses 1, used by 1
- [templates `app/views/invoices`](views/invoices.md) · Templates: files `2 .erb`. · uses 1, used by 1
- [templates `app/views/parts`](views/parts.md) · Templates: files `4 .erb`. · uses 2, used by 1
- [templates `app/views/repair_mailer`](views/repair_mailer.md) · Templates: files `2 .erb`. · uses 1, used by 1

### Row 2

- [templates `app/views/sessions`](views/sessions.md) · Templates: files `1 .erb`. · uses 1, used by 1

### Row 3

- [templates `app/views/repairs`](views/repairs.md) · Templates: files `7 .erb`. · uses 3, used by 2

### Row 4

- [templates `app/views/layouts`](views/layouts.md) · Templates: files `2 .erb`. · uses 4, used by 8
- [templates `app/views/shared`](views/shared.md) · Templates: files `3 .erb`. · uses 0, used by 5
