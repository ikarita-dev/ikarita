---
type: Part
title: "Rails models app/models"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `.`](../../@root.md) › [folder `app`](../app.md) › Rails models `app/models`

# Rails models `app/models`

- Kind: Rails models
- Code: [`app/models/application_record.rb`](../../../../../app/models/application_record.rb)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Rails controllers `app/controllers`](controllers.md) · approximate · 2 relations of parts inside · [`app/controllers/appointments_controller.rb:8`](../../../../../app/controllers/appointments_controller.rb#L8)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]
  ruby_app___Aroot__app__models["Rails models models"]:::this
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models
  classDef this stroke-width:3px
```

## Inside

This part has 7 parts inside, 1 related part outside and 11 relations.

```mermaid
flowchart TB
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  subgraph ruby_app___Aroot__app__models ["Rails models models"]
    ruby_app___Aroot__app__models__application_Urecord_T2erb["Ruby file application_record.rb"]
    ruby_app___Aroot__app__models__appointment_T2erb["Ruby file appointment.rb"]
    ruby_app___Aroot__app__models__appointment_Ureminder_Upreference_T2erb["Ruby file appointment_reminder_preference.rb"]
    ruby_app___Aroot__app__models__note_T2erb["Ruby file note.rb"]
    ruby_app___Aroot__app__models__patient_T2erb["Ruby file patient.rb"]
    ruby_app___Aroot__app__models__staff_Umember_T2erb["Ruby file staff_member.rb"]
    ruby_app___Aroot__app__models__billing["folder billing"]
  end
  ruby_app___Aroot__app__models__appointment_T2erb -.-> ruby_app___Aroot__app__models__patient_T2erb
  ruby_app___Aroot__app__models__appointment_T2erb -.-> ruby_app___Aroot__app__models__staff_Umember_T2erb
  ruby_app___Aroot__app__models__appointment_T2erb -.-> ruby_app___Aroot__app__models__billing
  ruby_app___Aroot__app__models__appointment_Ureminder_Upreference_T2erb -.-> ruby_app___Aroot__app__models__appointment_T2erb
  ruby_app___Aroot__app__models__note_T2erb -.-> ruby_app___Aroot__app__models__patient_T2erb
  ruby_app___Aroot__app__models__patient_T2erb -.-> ruby_app___Aroot__app__models__appointment_T2erb
  ruby_app___Aroot__app__models__patient_T2erb -.-> ruby_app___Aroot__app__models__note_T2erb
  ruby_app___Aroot__app__models__staff_Umember_T2erb -.-> ruby_app___Aroot__app__models__appointment_T2erb
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models__appointment_T2erb
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models__patient_T2erb
  ruby_app___Aroot__app__models__billing -.-> ruby_app___Aroot__app__models__appointment_T2erb
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `app/models/application_record.rb`](models/application_record~2erb.md) · No description yet. · uses 0, used by 0
- [Ruby file `app/models/appointment_reminder_preference.rb`](models/appointment_reminder_preference~2erb.md) · When and how a patient wants a reminder of an appointment. · uses 1, used by 0

### Row 2

- [Ruby file `app/models/appointment.rb`](models/appointment~2erb.md) · One visit of a patient at a time with a member of the staff. · uses 3, used by 5

### Row 3

- [Ruby file `app/models/note.rb`](models/note~2erb.md) · A text that a member of the staff writes. · uses 1, used by 1
- [Ruby file `app/models/patient.rb`](models/patient~2erb.md) · A person who visits the clinic. · uses 2, used by 3
- [Ruby file `app/models/staff_member.rb`](models/staff_member~2erb.md) · A doctor or a nurse of the clinic. · uses 1, used by 1
- [folder `app/models/billing`](models/billing.md) · No description yet. · uses 1, used by 1
