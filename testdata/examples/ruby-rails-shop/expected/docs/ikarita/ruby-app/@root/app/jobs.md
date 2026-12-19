---
type: Part
title: "folder app/jobs"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `shop`](../../@root.md) › [folder `app`](../app.md) › folder `app/jobs`

# folder `app/jobs`

- Kind: folder
- Code: [`app/jobs/application_job.rb`](../../../../../app/jobs/application_job.rb)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

None.

## Used by

- [folder `app/controllers`](controllers.md) · approximate · 1 relation of a part inside · [`app/controllers/orders_controller.rb:9`](../../../../../app/controllers/orders_controller.rb#L9)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__controllers["folder controllers"]
  ruby_app___Aroot__app__jobs["folder jobs"]:::this
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__jobs
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  ruby_app___Aroot__app__controllers["folder controllers"]:::outside
  subgraph ruby_app___Aroot__app__jobs ["folder jobs"]
    ruby_app___Aroot__app__jobs__application_Ujob_T2erb["Ruby file application_job.rb"]
    ruby_app___Aroot__app__jobs__receipt_Ujob_T2erb["Ruby file receipt_job.rb"]
  end
  ruby_app___Aroot__app__jobs__receipt_Ujob_T2erb -.-> ruby_app___Aroot__app__jobs__application_Ujob_T2erb
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__jobs__receipt_Ujob_T2erb
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `app/jobs/receipt_job.rb`](jobs/receipt_job~2erb.md) · Writes the receipt of an order to the storage. · uses 1, used by 1

### Row 2

- [Ruby file `app/jobs/application_job.rb`](jobs/application_job~2erb.md) · No description in the code. · uses 0, used by 1
