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

- [PostgreSQL database `PostgreSQL`](../../../data-store/database-postgresql.md) · exact · 1 relation of a part inside · [`app/models/application_record.rb:2`](../../../../../app/models/application_record.rb#L2)

## Used by

- [Rails controllers `app/controllers`](controllers.md) · approximate · 9 relations of parts inside · [`app/controllers/application_controller.rb:10`](../../../../../app/controllers/application_controller.rb#L10)
- [Rails jobs `app/jobs`](jobs.md) · approximate · 1 relation of a part inside · [`app/jobs/collection_reminder_job.rb:6`](../../../../../app/jobs/collection_reminder_job.rb#L6)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]
  ruby_app___Aroot__app__jobs["Rails jobs jobs"]
  ruby_app___Aroot__app__models["Rails models models"]:::this
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__jobs -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__models --> data_store__database_postgresql
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 8 parts inside, 3 related parts outside and 21 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `app/models/application_record.rb`](models/application_record~2erb.md) · The base of each model of the workshop. · uses 1, used by 0
- [Ruby file `app/models/bike.rb`](models/bike~2erb.md) · One bike of a customer, known by its frame number. · uses 2, used by 3

### Row 2

- [Ruby file `app/models/repair.rb`](models/repair~2erb.md) · The work on one bike: the hours, the fitted parts and the day when it is ready. · uses 5, used by 6

### Row 3

- [Ruby file `app/models/customer.rb`](models/customer~2erb.md) · A person who brings bikes to the workshop. · uses 1, used by 2
- [Ruby file `app/models/fitted_part.rb`](models/fitted_part~2erb.md) · The number of one part that a repair uses. · uses 2, used by 2
- [Ruby file `app/models/invoice.rb`](models/invoice~2erb.md) · What a customer pays for one repair. · uses 1, used by 2
- [Ruby file `app/models/mechanic.rb`](models/mechanic~2erb.md) · A person of the staff who signs in and repairs bikes. · uses 1, used by 2
- [Ruby file `app/models/part.rb`](models/part~2erb.md) · A part in the stock, with its price. · uses 1, used by 3
