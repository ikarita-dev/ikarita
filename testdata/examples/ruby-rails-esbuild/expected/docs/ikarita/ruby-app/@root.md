---
type: Part
title: "Rails app ."
description: "The phone desk: calls between the support team and the customers."
x-ikarita-format: "1"
---

[Map](../README.md) › Rails app `.`

# Rails app `.`

- Kind: Rails app
- Output: website
- Code: [`config/application.rb`](../../../config/application.rb)
- Tags: `@hotwired/stimulus`, `rails`, `stimulus-rails`
- Module: `PhoneDesk`

## What it does

> The phone desk: calls between the support team and the customers.

Not on the map: 1 test.

## Entry points and pages

- Page `public/about.html` · [static folder `public`](@root/public.md) · [`public/about.html`](../../../public/about.html)

## Uses

- [AI service `Anthropic`](../outside-service/service-anthropic.md) · exact · package `@ai-sdk/anthropic`, and 1 relation of a part inside · [`package.json:10`](../../../package.json#L10)
- [SMS service `Twilio`](../outside-service/service-twilio.md) · exact · package `twilio-ruby`, package `@twilio/voice-sdk`, and 2 relations of parts inside · [`Gemfile:7`](../../../Gemfile#L7)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot("Rails app . · website"):::this
  outside_service__service_anthropic[/"AI service Anthropic"/]
  outside_service__service_twilio[/"SMS service Twilio"/]
  ruby_app___Aroot --> outside_service__service_anthropic
  ruby_app___Aroot --> outside_service__service_twilio
  classDef this stroke-width:3px
```

## Inside

This part has 3 parts inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  outside_service__service_anthropic[/"AI service Anthropic"/]:::outside
  outside_service__service_twilio[/"SMS service Twilio"/]:::outside
  subgraph ruby_app___Aroot ["Rails app . · website"]
    ruby_app___Aroot__config["settings config"]
    ruby_app___Aroot__app["folder app"]
    ruby_app___Aroot__public["static folder public"]
  end
  ruby_app___Aroot__app --> outside_service__service_anthropic
  ruby_app___Aroot__app --> outside_service__service_twilio
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [settings `config`](@root/config.md) · Settings: files `1 .rb`. · uses 0, used by 0
- [folder `app`](@root/app.md) · No description yet. · uses 2, used by 0
- [static folder `public`](@root/public.md) · Static folder: files `3 .html`. · uses 0, used by 0
