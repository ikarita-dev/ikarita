---
type: Part
title: "templates app/views/parts"
description: "Templates: files `4 .erb`."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [templates `app/views`](../views.md) › templates `app/views/parts`

# templates `app/views/parts`

- Kind: templates
- Code: [`app/views/parts/`](../../../../../../app/views/parts/)

## What it does

- Files: `4 .erb`

## Entry points and pages

None.

## Uses

- [templates `app/views/layouts`](layouts.md) · exact · includes `layouts/application.html.erb` · [`app/views/parts/edit.html.erb`](../../../../../../app/views/parts/edit.html.erb)
- [templates `app/views/shared`](shared.md) · exact · includes `shared/_errors.html.erb` · [`app/views/parts/_form.html.erb:2`](../../../../../../app/views/parts/_form.html.erb#L2)

Indirect: 3 more parts, through the parts above.

## Used by

- [Rails controllers `app/controllers`](../controllers.md) · exact · 1 relation of a part inside · [`app/controllers/parts_controller.rb:5`](../../../../../../app/controllers/parts_controller.rb#L5)

## Addresses to check

- `_form.html.erb`: `/parts`, `/parts/:id`, `/parts/:id/edit`, `/parts/new`
- `edit.html.erb`: `/parts/:id`, `/parts/:id/edit`
- `index.html.erb`: `/parts`
- `new.html.erb`: `/parts`, `/parts/new`

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  ruby_app___Aroot__app__views__layouts["templates layouts"]
  ruby_app___Aroot__app__views__parts["templates parts"]:::this
  ruby_app___Aroot__app__views__shared["templates shared"]
  ruby_app___Aroot__app__controllers --> ruby_app___Aroot__app__views__parts
  ruby_app___Aroot__app__views__parts --> ruby_app___Aroot__app__views__layouts
  ruby_app___Aroot__app__views__parts --> ruby_app___Aroot__app__views__shared
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
