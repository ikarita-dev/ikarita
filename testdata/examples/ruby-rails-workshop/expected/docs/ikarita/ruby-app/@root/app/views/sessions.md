---
type: Part
title: "templates app/views/sessions"
description: "Templates: files `1 .erb`."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [templates `app/views`](../views.md) › templates `app/views/sessions`

# templates `app/views/sessions`

- Kind: templates
- Code: [`app/views/sessions/`](../../../../../../app/views/sessions/)

## What it does

- Files: `1 .erb`

## Entry points and pages

None.

## Uses

- [templates `app/views/layouts`](layouts.md) · exact · includes `layouts/application.html.erb` · [`app/views/sessions/new.html.erb`](../../../../../../app/views/sessions/new.html.erb)

Indirect: 4 more parts, through the parts above.

## Used by

- [Rails controllers `app/controllers`](../controllers.md) · exact · 1 relation of a part inside · [`app/controllers/sessions_controller.rb:6`](../../../../../../app/controllers/sessions_controller.rb#L6)

## Addresses to check

- `new.html.erb`: `/session`, `/session/new`

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  ruby_app___Aroot__app__views__layouts["templates layouts"]
  ruby_app___Aroot__app__views__sessions["templates sessions"]:::this
  ruby_app___Aroot__app__controllers --> ruby_app___Aroot__app__views__sessions
  ruby_app___Aroot__app__views__sessions --> ruby_app___Aroot__app__views__layouts
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
