---
type: Part
title: "error tracking Sentry"
description: "Error tracking."
x-ikarita-format: "1"
---

[Map](../README.md) › error tracking `Sentry`

# error tracking `Sentry`

- Kind: error tracking
- Role: outside service
- Code: [`Gemfile:4`](../../../Gemfile#L4)

## Used for

`. › app › helpers ›`

- [Ruby file `app/helpers/cards_helper.rb`](../ruby-app/@root/app/helpers/cards_helper~2erb.md): Draws a card around a note. Package `sentry-ruby`.

## What it does

- Package: `sentry-ruby in Gemfile`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [Rails app `.`](../ruby-app/@root.md) · exact · package `sentry-ruby`, and 1 relation of a part inside · [`Gemfile:4`](../../../Gemfile#L4)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot("Rails app . · website")
  outside_service__service_sentry[/"error tracking Sentry"/]:::this
  ruby_app___Aroot --> outside_service__service_sentry
  classDef this stroke-width:3px
```
