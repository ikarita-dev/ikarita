---
type: Part
title: "templates app/views/invoice_mailer"
description: "Templates: files `1 .erb`."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [templates `app/views`](../views.md) › templates `app/views/invoice_mailer`

# templates `app/views/invoice_mailer`

- Kind: templates
- Code: [`app/views/invoice_mailer/`](../../../../../../app/views/invoice_mailer/)

## What it does

- Files: `1 .erb`

## Entry points and pages

None.

## Uses

- [templates `app/views/layouts`](layouts.md) · exact · includes `layouts/mailer.html.erb` · [`app/views/invoice_mailer/issued.html.erb`](../../../../../../app/views/invoice_mailer/issued.html.erb)

Indirect: 4 more parts, through the parts above.

## Used by

- [Rails mailers `app/mailers`](../mailers.md) · exact · 1 relation of a part inside · [`app/mailers/invoice_mailer.rb:3`](../../../../../../app/mailers/invoice_mailer.rb#L3)

## Addresses to check

- `issued.html.erb`: `/repairs/:repair_id/invoice`

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__mailers["Rails mailers mailers"]:::outside
  ruby_app___Aroot__app__views__invoice_Umailer["templates invoice_mailer"]:::this
  ruby_app___Aroot__app__views__layouts["templates layouts"]
  ruby_app___Aroot__app__mailers --> ruby_app___Aroot__app__views__invoice_Umailer
  ruby_app___Aroot__app__views__invoice_Umailer --> ruby_app___Aroot__app__views__layouts
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
