---
type: Part
title: "Ruby file admin/app/services/export.rb"
description: "Writes the archive of the orders to S3."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `admin`](../../../admin.md) › [folder `admin/app`](../../app.md) › [folder `admin/app/services`](../services.md) › Ruby file `admin/app/services/export.rb`

# Ruby file `admin/app/services/export.rb`

- Kind: Ruby file
- Code: [`admin/app/services/export.rb`](../../../../../../admin/app/services/export.rb)

## What it does

> Writes the archive of the orders to S3.

## Entry points and pages

None.

## Uses

- [object storage `S3 storage`](../../../../outside-service/service-s3.md) · exact · package `aws-sdk-s3` · [`admin/app/services/export.rb:1`](../../../../../../admin/app/services/export.rb#L1)
- [payment service `Stripe`](../../../../outside-service/service-stripe.md) · exact · package `stripe` · [`admin/app/services/export.rb:8`](../../../../../../admin/app/services/export.rb#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app__admin__app__services__export_T2erb["Ruby file export.rb"]:::this
  outside_service__service_s3[/"object storage S3 storage"/]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  ruby_app__admin__app__services__export_T2erb --> outside_service__service_s3
  ruby_app__admin__app__services__export_T2erb --> outside_service__service_stripe
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
