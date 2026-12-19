---
type: Part
title: "Ruby file app/models/note.rb"
description: "A text that a member of the staff writes."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails models `app/models`](../models.md) › Ruby file `app/models/note.rb`

# Ruby file `app/models/note.rb`

- Kind: Ruby file
- Code: [`app/models/note.rb`](../../../../../../app/models/note.rb)
- Base class: `ApplicationRecord`

## What it does

> A text that a member of the staff writes.

## Entry points and pages

None.

## Uses

- [Ruby file `app/models/patient.rb`](patient~2erb.md) · approximate · constant `belongs_to :patient` · [`app/models/note.rb:4`](../../../../../../app/models/note.rb#L4)

Indirect: 3 more parts, through the parts above.

## Used by

- [Ruby file `app/models/patient.rb`](patient~2erb.md) · approximate · constant `has_many :notes` · [`app/models/patient.rb:4`](../../../../../../app/models/patient.rb#L4)

Indirect: 4 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__models__note_T2erb["Ruby file note.rb"]:::this
  ruby_app___Aroot__app__models__patient_T2erb["Ruby file patient.rb"]
  ruby_app___Aroot__app__models__note_T2erb -.-> ruby_app___Aroot__app__models__patient_T2erb
  ruby_app___Aroot__app__models__patient_T2erb -.-> ruby_app___Aroot__app__models__note_T2erb
  classDef this stroke-width:3px
```
