---
type: Part
title: "templates app/views/patients"
description: "Templates: files `4 .erb`."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [templates `app/views`](../views.md) › templates `app/views/patients`

# templates `app/views/patients`

- Kind: templates
- Code: [`app/views/patients/`](../../../../../../app/views/patients/)

## What it does

- Files: `4 .erb`

## Entry points and pages

None.

## Uses

- [templates `app/views/layouts`](layouts.md) · exact · includes `layouts/application.html.erb` · [`app/views/patients/edit.html.erb`](../../../../../../app/views/patients/edit.html.erb)

## Used by

- [Rails controllers `app/controllers`](../controllers.md) · exact · 1 relation of a part inside · [`app/controllers/patients_controller.rb:3`](../../../../../../app/controllers/patients_controller.rb#L3)

## Addresses to check

- `_form.html.erb`: `/patients/:id/edit`
- `edit.html.erb`: `/patients/:id/edit`
- `index.html.erb`: `/patients`
- `show.html.erb`: `/patients/:id`

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  ruby_app___Aroot__app__views__layouts["templates layouts"]
  ruby_app___Aroot__app__views__patients["templates patients"]:::this
  ruby_app___Aroot__app__controllers --> ruby_app___Aroot__app__views__patients
  ruby_app___Aroot__app__views__patients --> ruby_app___Aroot__app__views__layouts
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
