---
type: Part
title: "crate fleet-auth"
description: "Checks who the caller is."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `fleet-auth`

# crate `fleet-auth`

- Kind: crate
- Output: library
- Code: [`crates/fleet-auth/src/lib.rs`](../../../crates/fleet-auth/src/lib.rs)
- Tags: `worker`

## What it does

> Checks who the caller is.

## Entry points and pages

None.

## Uses

- [crate `fleet-config`](fleet-config.md) · exact · Cargo dependency · [`crates/fleet-auth/Cargo.toml:10`](../../../crates/fleet-auth/Cargo.toml#L10)
- [crate `fleet-domain`](fleet-domain.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-auth/Cargo.toml:8`](../../../crates/fleet-auth/Cargo.toml#L8)
- [crate `fleet-errors`](fleet-errors.md) · exact · Cargo dependency · [`crates/fleet-auth/Cargo.toml:11`](../../../crates/fleet-auth/Cargo.toml#L11)
- [crate `fleet-storage`](fleet-storage.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-auth/Cargo.toml:9`](../../../crates/fleet-auth/Cargo.toml#L9)
- [crate `fleet-types`](fleet-types.md) · exact · Cargo dependency · [`crates/fleet-auth/Cargo.toml:12`](../../../crates/fleet-auth/Cargo.toml#L12)
- [KV namespace `SESSIONS`](../data-store/kv-+sessions.md) · exact · 1 relation of a part inside · [`crates/fleet-auth/src/store.rs:10`](../../../crates/fleet-auth/src/store.rs#L10)

Indirect: 3 more parts, through the parts above.

## Used by

- [crate `fleet-admin`](fleet-admin.md) · exact · Cargo dependency · [`crates/fleet-admin/Cargo.toml:12`](../../../crates/fleet-admin/Cargo.toml#L12)
- [crate `fleet-api`](fleet-api.md) · exact · Cargo dependency · [`crates/fleet-api/Cargo.toml:18`](../../../crates/fleet-api/Cargo.toml#L18)
- [crate `fleet-drivers`](fleet-drivers.md) · exact · Cargo dependency · [`crates/fleet-drivers/Cargo.toml:10`](../../../crates/fleet-drivers/Cargo.toml#L10)
- [crate `fleet-webhooks`](fleet-webhooks.md) · exact · Cargo dependency · [`crates/fleet-webhooks/Cargo.toml:14`](../../../crates/fleet-webhooks/Cargo.toml#L14)

Indirect: 2 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This level has 6 parts inside, 3 related parts outside and 8 relations.

```mermaid
flowchart TB
  crate__fleet_domain("crate fleet-domain · library"):::outside
  crate__fleet_storage("crate fleet-storage · library"):::outside
  data_store__kv__Psessions[("KV namespace SESSIONS")]:::outside
  subgraph crate__fleet_auth ["crate fleet-auth · library"]
    crate__fleet_auth__convert["module convert"]
    crate__fleet_auth__error["module error"]
    crate__fleet_auth__model["module model"]
    crate__fleet_auth__rules["module rules"]
    crate__fleet_auth__service["module service"]
    crate__fleet_auth__store["module store"]
  end
  crate__fleet_auth__convert -.-> crate__fleet_auth__model
  crate__fleet_auth__rules -.-> crate__fleet_auth__model
  crate__fleet_auth__service -.-> crate__fleet_domain
  crate__fleet_auth__service -.-> crate__fleet_storage
  crate__fleet_auth__service -.-> crate__fleet_auth__model
  crate__fleet_auth__service -.-> crate__fleet_auth__rules
  crate__fleet_auth__store --> data_store__kv__Psessions
  crate__fleet_auth__store -.-> crate__fleet_auth__model
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `fleet-auth::convert`](fleet-auth/convert.md) · Turns the sign-in of the staff into other forms. · uses 1, used by 0
- [module `fleet-auth::error`](fleet-auth/error.md) · No description in the code. · uses 0, used by 0
- [module `fleet-auth::service`](fleet-auth/service.md) · No description in the code. · uses 4, used by 0
- [module `fleet-auth::store`](fleet-auth/store.md) · Where the sign-in of the staff are kept. · uses 2, used by 0

### Row 2

- [module `fleet-auth::model`](fleet-auth/model.md) · The data of the sign-in of the staff. · uses 0, used by 4
- [module `fleet-auth::rules`](fleet-auth/rules.md) · No description in the code. · uses 1, used by 1
