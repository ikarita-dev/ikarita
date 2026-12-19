---
type: Part
title: "folder admin/app"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Rails app `admin`](../admin.md) › folder `admin/app`

# folder `admin/app`

- Kind: folder
- Code: [`admin/app/models/application_record.rb`](../../../../admin/app/models/application_record.rb)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [object storage `S3 storage`](../../outside-service/service-s3.md) · exact · 1 relation of a part inside · [`admin/app/services/export.rb:1`](../../../../admin/app/services/export.rb#L1)
- [payment service `Stripe`](../../outside-service/service-stripe.md) · exact · 1 relation of a part inside · [`admin/app/services/export.rb:8`](../../../../admin/app/services/export.rb#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app__admin__app["folder app"]:::this
  outside_service__service_s3[/"object storage S3 storage"/]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  ruby_app__admin__app --> outside_service__service_s3
  ruby_app__admin__app --> outside_service__service_stripe
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  outside_service__service_s3[/"object storage S3 storage"/]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  subgraph ruby_app__admin__app ["folder app"]
    ruby_app__admin__app__models["Rails models models"]
    ruby_app__admin__app__services["folder services"]
  end
  ruby_app__admin__app__services --> outside_service__service_s3
  ruby_app__admin__app__services --> outside_service__service_stripe
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Rails models `admin/app/models`](app/models.md) · No description in the code. · uses 0, used by 0
- [folder `admin/app/services`](app/services.md) · No description in the code. · uses 2, used by 0
