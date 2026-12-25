---
type: Part
title: "sign-in service Facebook sign-in"
description: "Sign-in service."
x-ikarita-format: "1"
---

[Map](../README.md) › sign-in service `Facebook sign-in`

# sign-in service `Facebook sign-in`

- Kind: sign-in service
- Role: outside service
- Code: [`Gemfile:8`](../../../Gemfile#L8)

## Used for

- [Rails app `.`](../ruby-app/@root.md): No description yet. Package `omniauth-facebook`.

## What it does

- Package: `omniauth-facebook in Gemfile`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [Rails app `.`](../ruby-app/@root.md) · exact · package `omniauth-facebook` · [`Gemfile:8`](../../../Gemfile#L8)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot("Rails app . · website")
  outside_service__service_facebook_sign_in[/"sign-in service Facebook sign-in"/]:::this
  ruby_app___Aroot --> outside_service__service_facebook_sign_in
  classDef this stroke-width:3px
```
