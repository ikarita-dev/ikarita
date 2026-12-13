---
type: Part
title: "module fleet-http-kit::model"
description: "The data of the helpers of the HTTP clients."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-http-kit`](../fleet-http-kit.md) › module `fleet-http-kit::model`

# module `fleet-http-kit::model`

- Kind: module
- Code: [`crates/fleet-http-kit/src/model.rs`](../../../../crates/fleet-http-kit/src/model.rs)

## What it does

> The data of the helpers of the HTTP clients.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `fleet-http-kit::rules`](rules.md) · approximate · `use` line · [`crates/fleet-http-kit/src/rules.rs:3`](../../../../crates/fleet-http-kit/src/rules.rs#L3)
- [module `fleet-http-kit::service`](service.md) · approximate · `use` line · [`crates/fleet-http-kit/src/service.rs:3`](../../../../crates/fleet-http-kit/src/service.rs#L3)
- [module `fleet-http-kit::store`](store.md) · approximate · `use` line · [`crates/fleet-http-kit/src/store.rs:3`](../../../../crates/fleet-http-kit/src/store.rs#L3)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_http_kit__model["module model"]:::this
  crate__fleet_http_kit__rules["module rules"]
  crate__fleet_http_kit__service["module service"]
  crate__fleet_http_kit__store["module store"]
  crate__fleet_http_kit__rules -.-> crate__fleet_http_kit__model
  crate__fleet_http_kit__service -.-> crate__fleet_http_kit__model
  crate__fleet_http_kit__store -.-> crate__fleet_http_kit__model
  classDef this stroke-width:3px
```
