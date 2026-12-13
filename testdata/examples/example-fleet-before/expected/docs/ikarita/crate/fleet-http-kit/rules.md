---
type: Part
title: "module fleet-http-kit::rules"
description: "The rules of the helpers of the HTTP clients."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-http-kit`](../fleet-http-kit.md) › module `fleet-http-kit::rules`

# module `fleet-http-kit::rules`

- Kind: module
- Code: [`crates/fleet-http-kit/src/rules.rs`](../../../../crates/fleet-http-kit/src/rules.rs)

## What it does

> The rules of the helpers of the HTTP clients.

## Entry points and pages

None.

## Uses

- [module `fleet-http-kit::model`](model.md) · approximate · `use` line · [`crates/fleet-http-kit/src/rules.rs:3`](../../../../crates/fleet-http-kit/src/rules.rs#L3)

## Used by

- [module `fleet-http-kit::service`](service.md) · approximate · `use` line · [`crates/fleet-http-kit/src/service.rs:4`](../../../../crates/fleet-http-kit/src/service.rs#L4)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_http_kit__model["module model"]
  crate__fleet_http_kit__rules["module rules"]:::this
  crate__fleet_http_kit__service["module service"]
  crate__fleet_http_kit__rules -.-> crate__fleet_http_kit__model
  crate__fleet_http_kit__service -.-> crate__fleet_http_kit__rules
  classDef this stroke-width:3px
```
