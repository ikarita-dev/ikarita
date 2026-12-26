---
type: Part
title: "templates app/views/appointments"
description: "Templates: files `1 .jbuilder`."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [templates `app/views`](../views.md) › templates `app/views/appointments`

# templates `app/views/appointments`

- Kind: templates
- Code: [`app/views/appointments/`](../../../../../../app/views/appointments/)

## What it does

- Files: `1 .jbuilder`

## Entry points and pages

None.

## Uses

None.

## Used by

- [Rails controllers `app/controllers`](../controllers.md) · exact · 1 relation of a part inside · [`app/controllers/appointments_controller.rb:3`](../../../../../../app/controllers/appointments_controller.rb#L3)

## Addresses to check

- `index.json.jbuilder`: `/patients/:patient_id/appointments`

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  ruby_app___Aroot__app__views__appointments["templates appointments"]:::this
  ruby_app___Aroot__app__controllers --> ruby_app___Aroot__app__views__appointments
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
