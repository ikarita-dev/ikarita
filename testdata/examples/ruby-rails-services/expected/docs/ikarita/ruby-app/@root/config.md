---
type: Part
title: "settings config"
description: "Settings: files `4 .rb, 2 .yml`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Rails app `.`](../@root.md) › settings `config`

# settings `config`

- Kind: settings
- Code: [`config/`](../../../../config/)

## What it does

- Files: `4 .rb, 2 .yml`
- Folders: `environments, initializers`

## Entry points and pages

None.

## Uses

- [folder `app`](app.md) · exact · 1 relation of a part inside · [`config/routes.rb:2`](../../../../config/routes.rb#L2)
- [sign-in service `Google sign-in`](../../outside-service/service-google-sign-in.md) · exact · package `omniauth-google-oauth2` · [`config/initializers/devise.rb:2`](../../../../config/initializers/devise.rb#L2)
- [object storage `S3 storage`](../../outside-service/service-s3.md) · exact · package `aws-sdk-s3` · [`config/storage.yml:6`](../../../../config/storage.yml#L6)

Indirect: 2 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::this
  ruby_app___Aroot__app["folder app"]
  outside_service__service_google_sign_in[/"sign-in service Google sign-in"/]:::outside
  outside_service__service_s3[/"object storage S3 storage"/]:::outside
  ruby_app___Aroot__config --> ruby_app___Aroot__app
  ruby_app___Aroot__config --> outside_service__service_google_sign_in
  ruby_app___Aroot__config --> outside_service__service_s3
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  ruby_app___Aroot__app["folder app"]:::outside
  subgraph ruby_app___Aroot__config ["settings config"]
    ruby_app___Aroot__config__routes_T2erb["routes routes.rb"]
  end
  ruby_app___Aroot__config__routes_T2erb --> ruby_app___Aroot__app
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [routes `config/routes.rb`](config/routes~2erb.md) · Routes. · uses 1, used by 0
