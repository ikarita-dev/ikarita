---
type: Part
title: "web address api.nasa.gov"
description: "Web address."
x-ikarita-format: "1"
---

[Map](../README.md) › web address `api.nasa.gov`

# web address `api.nasa.gov`

- Kind: web address
- Role: outside service
- Code: [`src/space.rs:1`](../../../src/space.rs#L1)

## Used for

`reach ›`

- [module `reach::space`](../crate/reach/space.md): No description in the code. Address `api.nasa.gov`.

## What it does

- Host: `api.nasa.gov`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.
- Whether the code calls this address in production. The map found the address as a text in the code.

## Uses

None.

## Used by

- [crate `reach`](../crate/reach.md) · approximate · 1 relation of a part inside · [`src/space.rs:1`](../../../src/space.rs#L1)

## Neighbours

```mermaid
flowchart TB
  crate__reach("crate reach · binary")
  outside_service__web_address_nasa_Dgov[/"web address api.nasa.gov"/]:::this
  crate__reach -.-> outside_service__web_address_nasa_Dgov
  classDef this stroke-width:3px
```
