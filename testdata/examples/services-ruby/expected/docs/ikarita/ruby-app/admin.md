---
type: Part
title: "Rails app admin"
description: "The back office of the shop."
x-ikarita-format: "1"
---

[Map](../README.md) › Rails app `admin`

# Rails app `admin`

- Kind: Rails app
- Output: website
- Code: [`admin/config/application.rb`](../../../admin/config/application.rb)
- Tags: `rails`, `sequel`
- Module: `Admin`

## What it does

> The back office of the shop.

## Entry points and pages

None.

## Uses

- [object storage `S3 storage`](../outside-service/service-s3.md) · exact · package `aws-sdk-s3`, and 1 relation of a part inside · [`admin/Gemfile:5`](../../../admin/Gemfile#L5)
- [payment service `Stripe`](../outside-service/service-stripe.md) · exact · 1 relation of a part inside · [`admin/app/services/export.rb:8`](../../../admin/app/services/export.rb#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app__admin("Rails app admin · website"):::this
  outside_service__service_s3[/"object storage S3 storage"/]
  outside_service__service_stripe[/"payment service Stripe"/]
  ruby_app__admin --> outside_service__service_s3
  ruby_app__admin --> outside_service__service_stripe
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  outside_service__service_s3[/"object storage S3 storage"/]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  subgraph ruby_app__admin ["Rails app admin · website"]
    ruby_app__admin__config["settings config"]
    ruby_app__admin__app["folder app"]
  end
  ruby_app__admin__app --> outside_service__service_s3
  ruby_app__admin__app --> outside_service__service_stripe
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [settings `admin/config`](admin/config.md) · Settings: files `1 .rb`. · uses 0, used by 0
- [folder `admin/app`](admin/app.md) · No description yet. · uses 2, used by 0
