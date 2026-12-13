---
type: Part
title: "crate fleet-cli"
description: "The command-line tool of the staff of the fleet."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `fleet-cli`

# crate `fleet-cli`

- Kind: crate
- Output: binary
- Code: [`crates/fleet-cli/src/main.rs`](../../../crates/fleet-cli/src/main.rs)
- Tags: `clap`

## What it does

> The command-line tool of the staff of the fleet.

## Entry points and pages

- CLI `fleet assign` · [module `fleet-cli::routes`](fleet-cli/routes.md) · [`crates/fleet-cli/src/routes.rs:12`](../../../crates/fleet-cli/src/routes.rs#L12)
- CLI `fleet status` · [module `fleet-cli::routes`](fleet-cli/routes.md) · [`crates/fleet-cli/src/routes.rs:14`](../../../crates/fleet-cli/src/routes.rs#L14)

## Uses

- [crate `fleet-config`](fleet-config.md) · exact · Cargo dependency · [`crates/fleet-cli/Cargo.toml:12`](../../../crates/fleet-cli/Cargo.toml#L12)
- [crate `fleet-drivers`](fleet-drivers.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-cli/Cargo.toml:9`](../../../crates/fleet-cli/Cargo.toml#L9)
- [crate `fleet-errors`](fleet-errors.md) · exact · Cargo dependency · [`crates/fleet-cli/Cargo.toml:13`](../../../crates/fleet-cli/Cargo.toml#L13)
- [crate `fleet-orders`](fleet-orders.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-cli/Cargo.toml:8`](../../../crates/fleet-cli/Cargo.toml#L8)
- [crate `fleet-storage`](fleet-storage.md) · exact · Cargo dependency · [`crates/fleet-cli/Cargo.toml:11`](../../../crates/fleet-cli/Cargo.toml#L11)
- [crate `fleet-telemetry`](fleet-telemetry.md) · exact · Cargo dependency · [`crates/fleet-cli/Cargo.toml:15`](../../../crates/fleet-cli/Cargo.toml#L15)
- [crate `fleet-types`](fleet-types.md) · exact · Cargo dependency · [`crates/fleet-cli/Cargo.toml:14`](../../../crates/fleet-cli/Cargo.toml#L14)
- [crate `fleet-vehicles`](fleet-vehicles.md) · exact · Cargo dependency · [`crates/fleet-cli/Cargo.toml:10`](../../../crates/fleet-cli/Cargo.toml#L10)

Indirect: 7 more parts, through the parts above.

## Used by

None at this level.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This level has 5 parts inside, 2 related parts outside and 6 relations.

```mermaid
flowchart TB
  crate__fleet_drivers("crate fleet-drivers · library"):::outside
  crate__fleet_orders("crate fleet-orders · library"):::outside
  subgraph crate__fleet_cli ["crate fleet-cli · binary"]
    crate__fleet_cli__auth["module auth"]
    crate__fleet_cli__error["module error"]
    crate__fleet_cli__handlers["module handlers"]
    crate__fleet_cli__routes["module routes"]
    crate__fleet_cli__state["module state"]
  end
  crate__fleet_cli__auth -.-> crate__fleet_cli__state
  crate__fleet_cli__handlers -.-> crate__fleet_drivers
  crate__fleet_cli__handlers -.-> crate__fleet_orders
  crate__fleet_cli__handlers -.-> crate__fleet_cli__auth
  crate__fleet_cli__handlers -.-> crate__fleet_cli__state
  crate__fleet_cli__routes -.-> crate__fleet_cli__handlers
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `fleet-cli::error`](fleet-cli/error.md) · The errors of the command-line tool of the fleet. · uses 0, used by 0
- [module `fleet-cli::routes`](fleet-cli/routes.md) · The entry points of the command-line tool of the fleet. · uses 1, used by 0

### Row 2

- [module `fleet-cli::handlers`](fleet-cli/handlers.md) · The handlers of the command-line tool of the fleet. · uses 4, used by 1

### Row 3

- [module `fleet-cli::auth`](fleet-cli/auth.md) · No description in the code. · uses 1, used by 1
- [module `fleet-cli::state`](fleet-cli/state.md) · The state of the command-line tool of the fleet. · uses 0, used by 2
