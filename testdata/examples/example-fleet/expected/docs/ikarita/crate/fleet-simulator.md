---
type: Part
title: "crate fleet-simulator"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `fleet-simulator`

# crate `fleet-simulator`

- Kind: crate
- Output: binary
- Code: [`crates/fleet-simulator/src/main.rs`](../../../crates/fleet-simulator/src/main.rs)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [crate `fleet-config`](fleet-config.md) · exact · Cargo dependency · [`crates/fleet-simulator/Cargo.toml:13`](../../../crates/fleet-simulator/Cargo.toml#L13)
- [crate `fleet-domain`](fleet-domain.md) · exact · Cargo dependency · [`crates/fleet-simulator/Cargo.toml:11`](../../../crates/fleet-simulator/Cargo.toml#L11)
- [crate `fleet-events`](fleet-events.md) · exact · Cargo dependency · [`crates/fleet-simulator/Cargo.toml:12`](../../../crates/fleet-simulator/Cargo.toml#L12)
- [crate `fleet-geo`](fleet-geo.md) · exact · Cargo dependency · [`crates/fleet-simulator/Cargo.toml:10`](../../../crates/fleet-simulator/Cargo.toml#L10)
- [crate `fleet-routing`](fleet-routing.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-simulator/Cargo.toml:8`](../../../crates/fleet-simulator/Cargo.toml#L8)
- [crate `fleet-tracking`](fleet-tracking.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/fleet-simulator/Cargo.toml:9`](../../../crates/fleet-simulator/Cargo.toml#L9)

Indirect: 9 more parts, through the parts above.

## Used by

None at this level.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This level has 4 parts inside, 2 related parts outside and 6 relations.

```mermaid
flowchart TB
  crate__fleet_routing("crate fleet-routing · library"):::outside
  crate__fleet_tracking("crate fleet-tracking · library"):::outside
  subgraph crate__fleet_simulator ["crate fleet-simulator · binary"]
    crate__fleet_simulator__auth["module auth"]
    crate__fleet_simulator__handlers["module handlers"]
    crate__fleet_simulator__routes["module routes"]
    crate__fleet_simulator__state["module state"]
  end
  crate__fleet_simulator__auth -.-> crate__fleet_simulator__state
  crate__fleet_simulator__handlers -.-> crate__fleet_routing
  crate__fleet_simulator__handlers -.-> crate__fleet_tracking
  crate__fleet_simulator__handlers -.-> crate__fleet_simulator__auth
  crate__fleet_simulator__handlers -.-> crate__fleet_simulator__state
  crate__fleet_simulator__routes -.-> crate__fleet_simulator__handlers
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `fleet-simulator::routes`](fleet-simulator/routes.md) · The entry points of the simulator of the trips. · uses 1, used by 0

### Row 2

- [module `fleet-simulator::handlers`](fleet-simulator/handlers.md) · The handlers of the simulator of the trips. · uses 4, used by 1

### Row 3

- [module `fleet-simulator::auth`](fleet-simulator/auth.md) · Who may call the simulator of the trips. · uses 1, used by 1
- [module `fleet-simulator::state`](fleet-simulator/state.md) · The state of the simulator of the trips. · uses 0, used by 2
