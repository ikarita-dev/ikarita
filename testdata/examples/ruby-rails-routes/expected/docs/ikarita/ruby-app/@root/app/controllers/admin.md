---
type: Part
title: "folder app/controllers/admin"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails controllers `app/controllers`](../controllers.md) › folder `app/controllers/admin`

# folder `app/controllers/admin`

- Kind: folder
- Code: [`app/controllers/admin/dashboard_controller.rb`](../../../../../../app/controllers/admin/dashboard_controller.rb)

## What it does

No description yet.

## Entry points and pages

- REST `GET /admin` · [Ruby file `app/controllers/admin/dashboard_controller.rb`](admin/dashboard_controller~2erb.md) · [`app/controllers/admin/dashboard_controller.rb:4`](../../../../../../app/controllers/admin/dashboard_controller.rb#L4)
- REST `GET /admin/people` · [Ruby file `app/controllers/admin/patients_controller.rb`](admin/patients_controller~2erb.md) · [`app/controllers/admin/patients_controller.rb:4`](../../../../../../app/controllers/admin/patients_controller.rb#L4)

## Uses

None.

## Used by

- [settings `config`](../../config.md) · exact · 2 relations of parts inside · [`config/routes.rb:25`](../../../../../../config/routes.rb#L25)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  ruby_app___Aroot__app__controllers__admin["folder admin"]:::this
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers__admin
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  subgraph ruby_app___Aroot__app__controllers__admin ["folder admin"]
    ruby_app___Aroot__app__controllers__admin__dashboard_Ucontroller_T2erb["Ruby file dashboard_controller.rb"]
    ruby_app___Aroot__app__controllers__admin__patients_Ucontroller_T2erb["Ruby file patients_controller.rb"]
  end
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers__admin__dashboard_Ucontroller_T2erb
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers__admin__patients_Ucontroller_T2erb
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `app/controllers/admin/dashboard_controller.rb`](admin/dashboard_controller~2erb.md) · Shows the numbers of the clinic to an administrator. · uses 0, used by 1
- [Ruby file `app/controllers/admin/patients_controller.rb`](admin/patients_controller~2erb.md) · Lists all patients for an administrator. · uses 0, used by 1
