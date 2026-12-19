---
type: Part
title: "object storage S3 storage"
description: "Object storage."
x-ikarita-format: "1"
---

[Map](../README.md) › object storage `S3 storage`

# object storage `S3 storage`

- Kind: object storage
- Role: outside service
- Code: [`admin/Gemfile:5`](../../../admin/Gemfile#L5)

## Used for

`admin › app › services ›`

- [Ruby file `admin/app/services/export.rb`](../ruby-app/admin/app/services/export~2erb.md): Writes the archive of the orders to S3. Package `aws-sdk-s3`.

## What it does

- Package: `aws-sdk-s3 in admin/Gemfile`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [Rails app `admin`](../ruby-app/admin.md) · exact · package `aws-sdk-s3`, and 1 relation of a part inside · [`admin/Gemfile:5`](../../../admin/Gemfile#L5)

## Neighbours

```mermaid
flowchart TB
  ruby_app__admin("Rails app admin · website")
  outside_service__service_s3[/"object storage S3 storage"/]:::this
  ruby_app__admin --> outside_service__service_s3
  classDef this stroke-width:3px
```
