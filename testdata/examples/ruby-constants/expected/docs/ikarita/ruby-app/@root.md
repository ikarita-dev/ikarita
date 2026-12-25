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
- Tags: `rails`
- Module: `Shop`

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [payment service `Stripe`](../outside-service/service-stripe.md) · exact · package `stripe`, and 1 relation of a part inside · [`Gemfile:2`](../../../Gemfile#L2)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot("Rails app . · website"):::this
  outside_service__service_stripe[/"payment service Stripe"/]
  ruby_app___Aroot --> outside_service__service_stripe
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  subgraph ruby_app___Aroot ["Rails app . · website"]
    ruby_app___Aroot__config["settings config"]
    ruby_app___Aroot__app["folder app"]
  end
  ruby_app___Aroot__app --> outside_service__service_stripe
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [settings `config`](@root/config.md) · Settings: files `1 .rb`. · uses 0, used by 0
- [folder `app`](@root/app.md) · No description yet. · uses 1, used by 0
