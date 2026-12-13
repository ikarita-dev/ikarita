---
type: Part
title: "module fleet-config::model"
description: "The data of the settings."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-config`](../fleet-config.md) › module `fleet-config::model`

# module `fleet-config::model`

- Kind: module
- Code: [`crates/fleet-config/src/model.rs`](../../../../crates/fleet-config/src/model.rs)

## What it does

> The data of the settings.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `fleet-config::rules`](rules.md) · approximate · `use` line · [`crates/fleet-config/src/rules.rs:1`](../../../../crates/fleet-config/src/rules.rs#L1)
- [module `fleet-config::service`](service.md) · approximate · `use` line · [`crates/fleet-config/src/service.rs:1`](../../../../crates/fleet-config/src/service.rs#L1)
- [module `fleet-config::store`](store.md) · approximate · `use` line · [`crates/fleet-config/src/store.rs:1`](../../../../crates/fleet-config/src/store.rs#L1)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_config__model["module model"]:::this
  crate__fleet_config__rules["module rules"]
  crate__fleet_config__service["module service"]
  crate__fleet_config__store["module store"]
  crate__fleet_config__rules -.-> crate__fleet_config__model
  crate__fleet_config__service -.-> crate__fleet_config__model
  crate__fleet_config__store -.-> crate__fleet_config__model
  classDef this stroke-width:3px
```
