---
type: Part
title: "templates app/views"
description: "Templates: files `9 .erb, 1 .jbuilder`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `.`](../../@root.md) › [folder `app`](../app.md) › templates `app/views`

# templates `app/views`

- Kind: templates
- Code: [`app/views/`](../../../../../app/views/)

## What it does

- Files: `9 .erb, 1 .jbuilder`
- Folders: `appointment_mailer, appointments, layouts, pages, patients, …`

## Entry points and pages

None.

## Uses

None.

## Used by

- [Rails controllers `app/controllers`](controllers.md) · exact · 3 relations of parts inside · [`app/controllers/appointments_controller.rb:3`](../../../../../app/controllers/appointments_controller.rb#L3)
- [Rails mailers `app/mailers`](mailers.md) · exact · 1 relation of a part inside · [`app/mailers/appointment_mailer.rb:3`](../../../../../app/mailers/appointment_mailer.rb#L3)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]
  ruby_app___Aroot__app__mailers["Rails mailers mailers"]
  ruby_app___Aroot__app__views["templates views"]:::this
  ruby_app___Aroot__app__controllers --> ruby_app___Aroot__app__views
  ruby_app___Aroot__app__mailers --> ruby_app___Aroot__app__views
  classDef this stroke-width:3px
```

## Inside

This part has 6 parts inside, 2 related parts outside and 6 relations.

```mermaid
flowchart TB
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  ruby_app___Aroot__app__mailers["Rails mailers mailers"]:::outside
  subgraph ruby_app___Aroot__app__views ["templates views"]
    ruby_app___Aroot__app__views__appointment_Umailer["templates appointment_mailer"]
    ruby_app___Aroot__app__views__appointments["templates appointments"]
    ruby_app___Aroot__app__views__layouts["templates layouts"]
    ruby_app___Aroot__app__views__pages["templates pages"]
    ruby_app___Aroot__app__views__patients["templates patients"]
    ruby_app___Aroot__app__views__shared["templates shared"]
  end
  ruby_app___Aroot__app__controllers --> ruby_app___Aroot__app__views__appointments
  ruby_app___Aroot__app__controllers --> ruby_app___Aroot__app__views__pages
  ruby_app___Aroot__app__controllers --> ruby_app___Aroot__app__views__patients
  ruby_app___Aroot__app__mailers --> ruby_app___Aroot__app__views__appointment_Umailer
  ruby_app___Aroot__app__views__pages --> ruby_app___Aroot__app__views__layouts
  ruby_app___Aroot__app__views__patients --> ruby_app___Aroot__app__views__layouts
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [templates `app/views/appointment_mailer`](views/appointment_mailer.md) · Templates: files `1 .erb`. · uses 0, used by 1
- [templates `app/views/appointments`](views/appointments.md) · Templates: files `1 .jbuilder`. · uses 0, used by 1
- [templates `app/views/pages`](views/pages.md) · Templates: files `2 .erb`. · uses 1, used by 1
- [templates `app/views/patients`](views/patients.md) · Templates: files `4 .erb`. · uses 1, used by 1
- [templates `app/views/shared`](views/shared.md) · Templates: files `1 .erb`. · uses 0, used by 0

### Row 2

- [templates `app/views/layouts`](views/layouts.md) · Templates: files `1 .erb`. · uses 0, used by 2
