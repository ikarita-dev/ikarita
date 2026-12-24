---
type: Part
title: "code hosting service GitHub"
description: "Code hosting service."
x-ikarita-format: "1"
---

[Map](../README.md) › code hosting service `GitHub`

# code hosting service `GitHub`

- Kind: code hosting service
- Role: outside service
- Code: [`desk/config/packages/framework.yaml:5`](../../../desk/config/packages/framework.yaml#L5)

## Used for

- [Symfony app `desk`](../php-app/desk.md): No description yet. Address `api.github.com`.

## What it does

- Host: `api.github.com`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.
- Whether the code calls this address in production. The map found the address as a text in the code.

## Uses

None.

## Used by

- [Symfony app `desk`](../php-app/desk.md) · approximate · address `api.github.com` · [`desk/config/packages/framework.yaml:5`](../../../desk/config/packages/framework.yaml#L5)

## Neighbours

```mermaid
flowchart TB
  php_app__desk("Symfony app desk · website")
  outside_service__service_github[/"code hosting service GitHub"/]:::this
  php_app__desk -.-> outside_service__service_github
  classDef this stroke-width:3px
```
