---
type: Part
title: "Ruby file app/models/appointment.rb"
description: "One visit of a patient at a time with a member of the staff."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails models `app/models`](../models.md) › Ruby file `app/models/appointment.rb`

# Ruby file `app/models/appointment.rb`

- Kind: Ruby file
- Code: [`app/models/appointment.rb`](../../../../../../app/models/appointment.rb)
- Base class: `ApplicationRecord`

## What it does

> One visit of a patient at a time with a member of the staff.

## Entry points and pages

None.

## Uses

- [Ruby file `app/models/patient.rb`](patient~2erb.md) · approximate · `belongs_to :patient` · [`app/models/appointment.rb:3`](../../../../../../app/models/appointment.rb#L3)
- [Ruby file `app/models/staff_member.rb`](staff_member~2erb.md) · approximate · `belongs_to :doctor` · [`app/models/appointment.rb:4`](../../../../../../app/models/appointment.rb#L4)
- [folder `app/models/billing`](billing.md) · approximate · 1 relation of a part inside · [`app/models/appointment.rb:5`](../../../../../../app/models/appointment.rb#L5)

Indirect: 1 more part, through the parts above.

## Used by

- [Ruby file `app/models/appointment_reminder_preference.rb`](appointment_reminder_preference~2erb.md) · approximate · `belongs_to :appointment` · [`app/models/appointment_reminder_preference.rb:3`](../../../../../../app/models/appointment_reminder_preference.rb#L3)
- [Ruby file `app/models/patient.rb`](patient~2erb.md) · approximate · `has_many :appointments` · [`app/models/patient.rb:3`](../../../../../../app/models/patient.rb#L3)
- [Ruby file `app/models/staff_member.rb`](staff_member~2erb.md) · approximate · `has_many :appointments` · [`app/models/staff_member.rb:3`](../../../../../../app/models/staff_member.rb#L3)
- [Rails controllers `app/controllers`](../controllers.md) · approximate · 1 relation of a part inside · [`app/controllers/appointments_controller.rb:8`](../../../../../../app/controllers/appointments_controller.rb#L8)
- [folder `app/models/billing`](billing.md) · approximate · 1 relation of a part inside · [`app/models/billing/invoice.rb:4`](../../../../../../app/models/billing/invoice.rb#L4)

Indirect: 1 more part, through the parts above.

## Addresses to check

- `/patients/:patient_id/appointments`

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__models__appointment_T2erb["Ruby file appointment.rb"]:::this
  ruby_app___Aroot__app__models__appointment_Ureminder_Upreference_T2erb["Ruby file appointment_reminder_preference.rb"]
  ruby_app___Aroot__app__models__patient_T2erb["Ruby file patient.rb"]
  ruby_app___Aroot__app__models__staff_Umember_T2erb["Ruby file staff_member.rb"]
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  ruby_app___Aroot__app__models__billing["folder billing"]
  ruby_app___Aroot__app__models__appointment_T2erb -.-> ruby_app___Aroot__app__models__patient_T2erb
  ruby_app___Aroot__app__models__appointment_T2erb -.-> ruby_app___Aroot__app__models__staff_Umember_T2erb
  ruby_app___Aroot__app__models__appointment_T2erb -.-> ruby_app___Aroot__app__models__billing
  ruby_app___Aroot__app__models__appointment_Ureminder_Upreference_T2erb -.-> ruby_app___Aroot__app__models__appointment_T2erb
  ruby_app___Aroot__app__models__patient_T2erb -.-> ruby_app___Aroot__app__models__appointment_T2erb
  ruby_app___Aroot__app__models__staff_Umember_T2erb -.-> ruby_app___Aroot__app__models__appointment_T2erb
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models__appointment_T2erb
  ruby_app___Aroot__app__models__billing -.-> ruby_app___Aroot__app__models__appointment_T2erb
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
