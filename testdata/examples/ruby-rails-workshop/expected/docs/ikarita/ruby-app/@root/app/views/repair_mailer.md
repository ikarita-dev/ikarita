---
type: Part
title: "templates app/views/repair_mailer"
description: "Templates: files `2 .erb`."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [templates `app/views`](../views.md) › templates `app/views/repair_mailer`

# templates `app/views/repair_mailer`

- Kind: templates
- Code: [`app/views/repair_mailer/`](../../../../../../app/views/repair_mailer/)

## What it does

- Files: `2 .erb`

## Entry points and pages

None.

## Uses

- [templates `app/views/layouts`](layouts.md) · exact · includes `layouts/mailer.html.erb` · [`app/views/repair_mailer/ready.html.erb`](../../../../../../app/views/repair_mailer/ready.html.erb)

Indirect: 4 more parts, through the parts above.

## Used by

- [Rails mailers `app/mailers`](../mailers.md) · exact · 1 relation of a part inside · [`app/mailers/repair_mailer.rb:3`](../../../../../../app/mailers/repair_mailer.rb#L3)

## Addresses to check

- `ready.html.erb`: `/repairs/:id/finish`

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__mailers["Rails mailers mailers"]:::outside
  ruby_app___Aroot__app__views__layouts["templates layouts"]
  ruby_app___Aroot__app__views__repair_Umailer["templates repair_mailer"]:::this
  ruby_app___Aroot__app__mailers --> ruby_app___Aroot__app__views__repair_Umailer
  ruby_app___Aroot__app__views__repair_Umailer --> ruby_app___Aroot__app__views__layouts
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
