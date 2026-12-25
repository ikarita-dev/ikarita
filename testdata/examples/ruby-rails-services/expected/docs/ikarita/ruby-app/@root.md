---
type: Part
title: "Rails app ."
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../README.md) › Rails app `.`

# Rails app `.`

- Kind: Rails app
- Output: website
- Code: [`config/application.rb`](../../../config/application.rb)
- Tags: `devise`, `rails`
- Module: `Choir`

## What it does

No description yet.

Not on the map: 1 script.

## Entry points and pages

- REST `GET /` · [Ruby file `app/controllers/concerts_controller.rb`](@root/app/controllers/concerts_controller~2erb.md) · [`app/controllers/concerts_controller.rb:3`](../../../app/controllers/concerts_controller.rb#L3)
- REST `GET /concerts` · [Ruby file `app/controllers/concerts_controller.rb`](@root/app/controllers/concerts_controller~2erb.md) · [`app/controllers/concerts_controller.rb:3`](../../../app/controllers/concerts_controller.rb#L3)
- REST `GET /concerts/:id` · [Ruby file `app/controllers/concerts_controller.rb`](@root/app/controllers/concerts_controller~2erb.md) · [`app/controllers/concerts_controller.rb:7`](../../../app/controllers/concerts_controller.rb#L7)
- REST `POST /concerts` · [Ruby file `app/controllers/concerts_controller.rb`](@root/app/controllers/concerts_controller~2erb.md) · [`app/controllers/concerts_controller.rb:11`](../../../app/controllers/concerts_controller.rb#L11)
- Page `concerts/index.html.erb` · [Ruby file `app/controllers/concerts_controller.rb`](@root/app/controllers/concerts_controller~2erb.md) · [`app/views/concerts/index.html.erb`](../../../app/views/concerts/index.html.erb)
- Page `concerts/show.html.erb` · [Ruby file `app/controllers/concerts_controller.rb`](@root/app/controllers/concerts_controller~2erb.md) · [`app/views/concerts/show.html.erb`](../../../app/views/concerts/show.html.erb)

## Uses

- [PostgreSQL database `PostgreSQL`](../data-store/database-postgresql.md) · exact · package `pg`, and 1 relation of a part inside · [`Gemfile:4`](../../../Gemfile#L4)
- [sign-in service `Facebook sign-in`](../outside-service/service-facebook-sign-in.md) · exact · package `omniauth-facebook` · [`Gemfile:8`](../../../Gemfile#L8)
- [sign-in service `Google sign-in`](../outside-service/service-google-sign-in.md) · exact · package `omniauth-google-oauth2`, and 1 relation of a part inside · [`Gemfile:7`](../../../Gemfile#L7)
- [object storage `S3 storage`](../outside-service/service-s3.md) · exact · package `aws-sdk-s3`, and 1 relation of a part inside · [`Gemfile:9`](../../../Gemfile#L9)
- [payment service `Stripe`](../outside-service/service-stripe.md) · exact · package `stripe`, and 1 relation of a part inside · [`Gemfile:6`](../../../Gemfile#L6)
- [SMS service `Twilio`](../outside-service/service-twilio.md) · exact · package `twilio-ruby` · [`Gemfile:10`](../../../Gemfile#L10)

## Used by

None.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 2 parts inside, 4 related parts outside and 5 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  outside_service__service_google_sign_in[/"sign-in service Google sign-in"/]:::outside
  outside_service__service_s3[/"object storage S3 storage"/]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  subgraph ruby_app___Aroot ["Rails app . · website"]
    ruby_app___Aroot__config["settings config"]
    ruby_app___Aroot__app["folder app"]
  end
  ruby_app___Aroot__config --> ruby_app___Aroot__app
  ruby_app___Aroot__config --> outside_service__service_google_sign_in
  ruby_app___Aroot__config --> outside_service__service_s3
  ruby_app___Aroot__app --> data_store__database_postgresql
  ruby_app___Aroot__app --> outside_service__service_stripe
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [settings `config`](@root/config.md) · Settings: files `4 .rb, 2 .yml`. · uses 3, used by 0

### Row 2

- [folder `app`](@root/app.md) · No description yet. · uses 2, used by 1
