---
type: Part
title: "Ruby file app/models/appointment_reminder_preference.rb"
description: "When and how a patient wants a reminder of an appointment."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails models `app/models`](../models.md) › Ruby file `app/models/appointment_reminder_preference.rb`

# Ruby file `app/models/appointment_reminder_preference.rb`

- Kind: Ruby file
- Code: [`app/models/appointment_reminder_preference.rb`](../../../../../../app/models/appointment_reminder_preference.rb)
- Base class: `ApplicationRecord`

## What it does

> When and how a patient wants a reminder of an appointment.

## Entry points and pages

None.

## Uses

- [Ruby file `app/models/appointment.rb`](appointment~2erb.md) · approximate · `belongs_to :appointment` · [`app/models/appointment_reminder_preference.rb:3`](../../../../../../app/models/appointment_reminder_preference.rb#L3)

Indirect: 4 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__models__appointment_T2erb["Ruby file appointment.rb"]
  ruby_app___Aroot__app__models__appointment_Ureminder_Upreference_T2erb["Ruby file appointment_reminder_preference.rb"]:::this
  ruby_app___Aroot__app__models__appointment_Ureminder_Upreference_T2erb -.-> ruby_app___Aroot__app__models__appointment_T2erb
  classDef this stroke-width:3px
```
