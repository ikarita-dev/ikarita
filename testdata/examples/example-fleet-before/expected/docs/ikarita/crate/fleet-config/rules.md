---
type: Part
title: "module fleet-config::rules"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-config`](../fleet-config.md) › module `fleet-config::rules`

# module `fleet-config::rules`

- Kind: module
- Code: [`crates/fleet-config/src/rules.rs`](../../../../crates/fleet-config/src/rules.rs)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [module `fleet-config::model`](model.md) · approximate · `use` line · [`crates/fleet-config/src/rules.rs:1`](../../../../crates/fleet-config/src/rules.rs#L1)

## Used by

- [module `fleet-config::service`](service.md) · approximate · `use` line · [`crates/fleet-config/src/service.rs:2`](../../../../crates/fleet-config/src/service.rs#L2)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_config__model["module model"]
  crate__fleet_config__rules["module rules"]:::this
  crate__fleet_config__service["module service"]
  crate__fleet_config__rules -.-> crate__fleet_config__model
  crate__fleet_config__service -.-> crate__fleet_config__rules
  classDef this stroke-width:3px
```
