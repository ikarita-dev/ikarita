---
type: Part
title: "Ruby file app/models/patient.rb"
description: "A person who visits the clinic."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails models `app/models`](../models.md) › Ruby file `app/models/patient.rb`

# Ruby file `app/models/patient.rb`

- Kind: Ruby file
- Code: [`app/models/patient.rb`](../../../../../../app/models/patient.rb)
- Base class: `ApplicationRecord`

## What it does

> A person who visits the clinic.

## Entry points and pages

None.

## Uses

- [Ruby file `app/models/appointment.rb`](appointment~2erb.md) · approximate · `has_many :appointments` · [`app/models/patient.rb:3`](../../../../../../app/models/patient.rb#L3)
- [Ruby file `app/models/note.rb`](note~2erb.md) · approximate · `has_many :notes` · [`app/models/patient.rb:4`](../../../../../../app/models/patient.rb#L4)

Indirect: 2 more parts, through the parts above.

## Used by

- [Ruby file `app/models/appointment.rb`](appointment~2erb.md) · approximate · `belongs_to :patient` · [`app/models/appointment.rb:3`](../../../../../../app/models/appointment.rb#L3)
- [Ruby file `app/models/note.rb`](note~2erb.md) · approximate · `belongs_to :patient` · [`app/models/note.rb:4`](../../../../../../app/models/note.rb#L4)
- [Rails controllers `app/controllers`](../controllers.md) · approximate · 1 relation of a part inside · [`app/controllers/patients_controller.rb:4`](../../../../../../app/controllers/patients_controller.rb#L4)

Indirect: 3 more parts, through the parts above.

## Addresses to check

- `/patients`, `/patients/:id`

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__models__appointment_T2erb["Ruby file appointment.rb"]
  ruby_app___Aroot__app__models__note_T2erb["Ruby file note.rb"]
  ruby_app___Aroot__app__models__patient_T2erb["Ruby file patient.rb"]:::this
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  ruby_app___Aroot__app__models__appointment_T2erb -.-> ruby_app___Aroot__app__models__patient_T2erb
  ruby_app___Aroot__app__models__note_T2erb -.-> ruby_app___Aroot__app__models__patient_T2erb
  ruby_app___Aroot__app__models__patient_T2erb -.-> ruby_app___Aroot__app__models__appointment_T2erb
  ruby_app___Aroot__app__models__patient_T2erb -.-> ruby_app___Aroot__app__models__note_T2erb
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models__patient_T2erb
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
