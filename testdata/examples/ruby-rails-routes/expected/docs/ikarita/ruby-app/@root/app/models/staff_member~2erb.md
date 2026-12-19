---
type: Part
title: "Ruby file app/models/staff_member.rb"
description: "A doctor or a nurse of the clinic."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails models `app/models`](../models.md) › Ruby file `app/models/staff_member.rb`

# Ruby file `app/models/staff_member.rb`

- Kind: Ruby file
- Code: [`app/models/staff_member.rb`](../../../../../../app/models/staff_member.rb)
- Base class: `ApplicationRecord`

## What it does

> A doctor or a nurse of the clinic.

## Entry points and pages

None.

## Uses

- [Ruby file `app/models/appointment.rb`](appointment~2erb.md) · approximate · constant `has_many :appointments` · [`app/models/staff_member.rb:3`](../../../../../../app/models/staff_member.rb#L3)

Indirect: 3 more parts, through the parts above.

## Used by

- [Ruby file `app/models/appointment.rb`](appointment~2erb.md) · approximate · constant `belongs_to :doctor` · [`app/models/appointment.rb:4`](../../../../../../app/models/appointment.rb#L4)

Indirect: 4 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__models__appointment_T2erb["Ruby file appointment.rb"]
  ruby_app___Aroot__app__models__staff_Umember_T2erb["Ruby file staff_member.rb"]:::this
  ruby_app___Aroot__app__models__appointment_T2erb -.-> ruby_app___Aroot__app__models__staff_Umember_T2erb
  ruby_app___Aroot__app__models__staff_Umember_T2erb -.-> ruby_app___Aroot__app__models__appointment_T2erb
  classDef this stroke-width:3px
```
