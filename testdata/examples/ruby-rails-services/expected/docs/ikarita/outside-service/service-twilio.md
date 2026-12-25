---
type: Part
title: "SMS service Twilio"
description: "SMS service."
x-ikarita-format: "1"
---

[Map](../README.md) › SMS service `Twilio`

# SMS service `Twilio`

- Kind: SMS service
- Role: outside service
- Code: [`Gemfile:10`](../../../Gemfile#L10)

## Used for

- [Rails app `.`](../ruby-app/@root.md): No description yet. Package `twilio-ruby`.

## What it does

- Package: `twilio-ruby in Gemfile`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [Rails app `.`](../ruby-app/@root.md) · exact · package `twilio-ruby` · [`Gemfile:10`](../../../Gemfile#L10)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot("Rails app . · website")
  outside_service__service_twilio[/"SMS service Twilio"/]:::this
  ruby_app___Aroot --> outside_service__service_twilio
  classDef this stroke-width:3px
```
