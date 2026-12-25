---
type: Part
title: "templates app/views/appointment_mailer"
description: "Templates: files `1 .erb`."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [templates `app/views`](../views.md) › templates `app/views/appointment_mailer`

# templates `app/views/appointment_mailer`

- Kind: templates
- Code: [`app/views/appointment_mailer/`](../../../../../../app/views/appointment_mailer/)

## What it does

- Files: `1 .erb`

## Entry points and pages

None.

## Uses

None.

## Used by

- [Rails mailers `app/mailers`](../mailers.md) · exact · 1 relation of a part inside · [`app/mailers/appointment_mailer.rb:3`](../../../../../../app/mailers/appointment_mailer.rb#L3)

## Addresses to check

- `reminder.text.erb`: `/patients/:patient_id/appointments`

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__mailers["Rails mailers mailers"]:::outside
  ruby_app___Aroot__app__views__appointment_Umailer["templates appointment_mailer"]:::this
  ruby_app___Aroot__app__mailers --> ruby_app___Aroot__app__views__appointment_Umailer
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
