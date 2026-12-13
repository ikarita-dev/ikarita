---
type: Part
title: "module fleet-domain::model"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `fleet-domain`](../fleet-domain.md) › module `fleet-domain::model`

# module `fleet-domain::model`

- Kind: module
- Code: [`crates/fleet-domain/src/model.rs`](../../../../crates/fleet-domain/src/model.rs)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `fleet-domain::rules`](rules.md) · approximate · `use` line · [`crates/fleet-domain/src/rules.rs:3`](../../../../crates/fleet-domain/src/rules.rs#L3)
- [module `fleet-domain::service`](service.md) · approximate · `use` line · [`crates/fleet-domain/src/service.rs:3`](../../../../crates/fleet-domain/src/service.rs#L3)
- [module `fleet-domain::store`](store.md) · approximate · `use` line · [`crates/fleet-domain/src/store.rs:3`](../../../../crates/fleet-domain/src/store.rs#L3)

## Neighbours

```mermaid
flowchart TB
  crate__fleet_domain__model["module model"]:::this
  crate__fleet_domain__rules["module rules"]
  crate__fleet_domain__service["module service"]
  crate__fleet_domain__store["module store"]
  crate__fleet_domain__rules -.-> crate__fleet_domain__model
  crate__fleet_domain__service -.-> crate__fleet_domain__model
  crate__fleet_domain__store -.-> crate__fleet_domain__model
  classDef this stroke-width:3px
```
