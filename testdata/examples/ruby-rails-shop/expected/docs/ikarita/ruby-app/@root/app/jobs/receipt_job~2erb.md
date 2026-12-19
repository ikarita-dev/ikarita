---
type: Part
title: "Ruby file app/jobs/receipt_job.rb"
description: "Writes the receipt of an order to the storage."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails jobs `app/jobs`](../jobs.md) › Ruby file `app/jobs/receipt_job.rb`

# Ruby file `app/jobs/receipt_job.rb`

- Kind: Ruby file
- Code: [`app/jobs/receipt_job.rb`](../../../../../../app/jobs/receipt_job.rb)
- Base class: `ApplicationJob`

## What it does

> Writes the receipt of an order to the storage.

## Entry points and pages

None.

## Uses

- [object storage `S3 storage`](../../../../outside-service/service-s3.md) · exact · package `aws-sdk-s3` · [`app/jobs/receipt_job.rb:4`](../../../../../../app/jobs/receipt_job.rb#L4)

## Used by

- [Rails controllers `app/controllers`](../controllers.md) · approximate · 1 relation of a part inside · [`app/controllers/orders_controller.rb:9`](../../../../../../app/controllers/orders_controller.rb#L9)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__jobs__receipt_Ujob_T2erb["Ruby file receipt_job.rb"]:::this
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  outside_service__service_s3[/"object storage S3 storage"/]:::outside
  ruby_app___Aroot__app__jobs__receipt_Ujob_T2erb --> outside_service__service_s3
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__jobs__receipt_Ujob_T2erb
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
