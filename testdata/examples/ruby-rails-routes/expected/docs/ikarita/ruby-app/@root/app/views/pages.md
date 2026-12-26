---
type: Part
title: "templates app/views/pages"
description: "Templates: files `2 .erb`."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [templates `app/views`](../views.md) › templates `app/views/pages`

# templates `app/views/pages`

- Kind: templates
- Code: [`app/views/pages/`](../../../../../../app/views/pages/)

## What it does

- Files: `2 .erb`

## Entry points and pages

None.

## Uses

- [templates `app/views/layouts`](layouts.md) · exact · includes `layouts/application.html.erb` · [`app/views/pages/about.html.erb`](../../../../../../app/views/pages/about.html.erb)

## Used by

- [Rails controllers `app/controllers`](../controllers.md) · exact · 1 relation of a part inside · [`app/controllers/pages_controller.rb:3`](../../../../../../app/controllers/pages_controller.rb#L3)

## Addresses to check

- `about.html.erb`: `/about`
- `home.html.erb`: `/`

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  ruby_app___Aroot__app__views__layouts["templates layouts"]
  ruby_app___Aroot__app__views__pages["templates pages"]:::this
  ruby_app___Aroot__app__controllers --> ruby_app___Aroot__app__views__pages
  ruby_app___Aroot__app__views__pages --> ruby_app___Aroot__app__views__layouts
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
