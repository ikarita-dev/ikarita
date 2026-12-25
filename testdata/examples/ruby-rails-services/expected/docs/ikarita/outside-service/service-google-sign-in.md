---
type: Part
title: "sign-in service Google sign-in"
description: "Sign-in service."
x-ikarita-format: "1"
---

[Map](../README.md) › sign-in service `Google sign-in`

# sign-in service `Google sign-in`

- Kind: sign-in service
- Role: outside service
- Code: [`Gemfile:7`](../../../Gemfile#L7)

## Used for

`. ›`

- [settings `config`](../ruby-app/@root/config.md): Settings: files `4 .rb, 2 .yml`. Package `omniauth-google-oauth2`.

## What it does

- Package: `omniauth-google-oauth2 in Gemfile`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [Rails app `.`](../ruby-app/@root.md) · exact · package `omniauth-google-oauth2`, and 1 relation of a part inside · [`Gemfile:7`](../../../Gemfile#L7)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot("Rails app . · website")
  outside_service__service_google_sign_in[/"sign-in service Google sign-in"/]:::this
  ruby_app___Aroot --> outside_service__service_google_sign_in
  classDef this stroke-width:3px
```
