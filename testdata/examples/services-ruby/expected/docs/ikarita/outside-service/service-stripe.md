---
type: Part
title: "payment service Stripe"
description: "Payment service."
x-ikarita-format: "1"
---

[Map](../README.md) › payment service `Stripe`

# payment service `Stripe`

- Kind: payment service
- Role: outside service
- Code: [`admin/app/services/export.rb:8`](../../../admin/app/services/export.rb#L8)

## Used for

`admin › app › services ›`

- [Ruby file `admin/app/services/export.rb`](../ruby-app/admin/app/services/export~2erb.md): Writes the archive of the orders to S3. Package `stripe`.

## What it does

- Package: `stripe in admin/Gemfile`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [Rails app `admin`](../ruby-app/admin.md) · exact · 1 relation of a part inside · [`admin/app/services/export.rb:8`](../../../admin/app/services/export.rb#L8)

## Neighbours

```mermaid
flowchart TB
  ruby_app__admin("Rails app admin · website")
  outside_service__service_stripe[/"payment service Stripe"/]:::this
  ruby_app__admin --> outside_service__service_stripe
  classDef this stroke-width:3px
```
