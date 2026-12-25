---
type: Part
title: "Ruby file app/models/repair.rb"
description: "The work on one bike: the hours, the fitted parts and the day when it is ready."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails models `app/models`](../models.md) › Ruby file `app/models/repair.rb`

# Ruby file `app/models/repair.rb`

- Kind: Ruby file
- Code: [`app/models/repair.rb`](../../../../../../app/models/repair.rb)
- Base class: `ApplicationRecord`

## What it does

> The work on one bike: the hours, the fitted parts and the day when it is ready.

## Entry points and pages

None.

## Uses

- [Ruby file `app/models/bike.rb`](bike~2erb.md) · approximate · `belongs_to :bike` · [`app/models/repair.rb:5`](../../../../../../app/models/repair.rb#L5)
- [Ruby file `app/models/fitted_part.rb`](fitted_part~2erb.md) · approximate · `has_many :fitted_parts` · [`app/models/repair.rb:7`](../../../../../../app/models/repair.rb#L7)
- [Ruby file `app/models/invoice.rb`](invoice~2erb.md) · approximate · `has_one :invoice` · [`app/models/repair.rb:9`](../../../../../../app/models/repair.rb#L9)
- [Ruby file `app/models/mechanic.rb`](mechanic~2erb.md) · approximate · `belongs_to :mechanic` · [`app/models/repair.rb:6`](../../../../../../app/models/repair.rb#L6)
- [Ruby file `app/models/part.rb`](part~2erb.md) · approximate · `has_many :parts` · [`app/models/repair.rb:8`](../../../../../../app/models/repair.rb#L8)

Indirect: 1 more part, through the parts above.

## Used by

- [Ruby file `app/models/bike.rb`](bike~2erb.md) · approximate · `has_many :repairs` · [`app/models/bike.rb:4`](../../../../../../app/models/bike.rb#L4)
- [Ruby file `app/models/fitted_part.rb`](fitted_part~2erb.md) · approximate · `belongs_to :repair` · [`app/models/fitted_part.rb:3`](../../../../../../app/models/fitted_part.rb#L3)
- [Ruby file `app/models/invoice.rb`](invoice~2erb.md) · approximate · `belongs_to :repair` · [`app/models/invoice.rb:3`](../../../../../../app/models/invoice.rb#L3)
- [Ruby file `app/models/mechanic.rb`](mechanic~2erb.md) · approximate · `has_many :repairs` · [`app/models/mechanic.rb:4`](../../../../../../app/models/mechanic.rb#L4)
- [Rails controllers `app/controllers`](../controllers.md) · approximate · 2 relations of parts inside · [`app/controllers/invoices_controller.rb:13`](../../../../../../app/controllers/invoices_controller.rb#L13)
- [Rails jobs `app/jobs`](../jobs.md) · approximate · 1 relation of a part inside · [`app/jobs/collection_reminder_job.rb:6`](../../../../../../app/jobs/collection_reminder_job.rb#L6)

Indirect: 2 more parts, through the parts above.

## Addresses to check

- `/`, `/bikes/:id`, `/invoices`, `/invoices/:id`, `/repairs`, `/repairs/:id`, `/repairs/:id/collect`, `/repairs/:id/edit`, `/repairs/:id/finish`, `/repairs/:repair_id/invoice`, `/repairs/new`, approximate: `/invoices/:id/pay`

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
