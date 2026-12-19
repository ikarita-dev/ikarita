---
type: Part
title: "Ruby file app/jobs/receipt_job.rb"
description: "Writes the receipt of an order to the storage."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `shop`](../../../@root.md) › [folder `app`](../../app.md) › [folder `app/jobs`](../jobs.md) › Ruby file `app/jobs/receipt_job.rb`

# Ruby file `app/jobs/receipt_job.rb`

- Kind: Ruby file
- Code: [`app/jobs/receipt_job.rb`](../../../../../../app/jobs/receipt_job.rb)

## What it does

> Writes the receipt of an order to the storage.

## Entry points and pages

None.

## Uses

- [Ruby file `app/jobs/application_job.rb`](application_job~2erb.md) · approximate · constant `ApplicationJob` · [`app/jobs/receipt_job.rb:2`](../../../../../../app/jobs/receipt_job.rb#L2)

## Used by

- [folder `app/controllers`](../controllers.md) · approximate · 1 relation of a part inside · [`app/controllers/orders_controller.rb:9`](../../../../../../app/controllers/orders_controller.rb#L9)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__jobs__application_Ujob_T2erb["Ruby file application_job.rb"]
  ruby_app___Aroot__app__jobs__receipt_Ujob_T2erb["Ruby file receipt_job.rb"]:::this
  ruby_app___Aroot__app__controllers["folder controllers"]:::outside
  ruby_app___Aroot__app__jobs__receipt_Ujob_T2erb -.-> ruby_app___Aroot__app__jobs__application_Ujob_T2erb
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__jobs__receipt_Ujob_T2erb
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
