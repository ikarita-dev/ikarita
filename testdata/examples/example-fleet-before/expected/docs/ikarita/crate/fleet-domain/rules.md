---
type: Part
title: "module fleet-domain::rules"
description: "The rules of the words of the fleet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-domain`](../fleet-domain.md) › module `fleet-domain::rules`

# module `fleet-domain::rules`

- Kind: module
- Code: [`crates/fleet-domain/src/rules.rs`](../../../../crates/fleet-domain/src/rules.rs)

## What it does

> The rules of the words of the fleet.

## Entry points and pages

None.

## Uses

- [module `fleet-domain::model`](model.md) · approximate · `use` line · [`crates/fleet-domain/src/rules.rs:3`](../../../../crates/fleet-domain/src/rules.rs#L3)

## Used by

- [module `fleet-domain::service`](service.md) · approximate · `use` line · [`crates/fleet-domain/src/service.rs:4`](../../../../crates/fleet-domain/src/service.rs#L4)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_domain__model["module model"]
  crate__fleet_domain__rules["module rules"]:::this
  crate__fleet_domain__service["module service"]
  crate__fleet_domain__rules -.-> crate__fleet_domain__model
  crate__fleet_domain__service -.-> crate__fleet_domain__rules
  classDef this stroke-width:3px
```
