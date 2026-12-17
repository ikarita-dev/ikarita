---
type: Part
title: "crate forms"
description: "Each form of a variable in Rust."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `forms`

# crate `forms`

- Kind: crate
- Output: library
- Code: [`rust/src/lib.rs`](../../../rust/src/lib.rs)
- Tags: `worker`

## What it does

The `description` in `Cargo.toml`: Each form of a variable in Rust.

The doc comment:

> Each form of a variable in Rust.

## Entry points and pages

None.

## Uses

- [payment service `Stripe`](../outside-service/service-stripe.md) · exact · package `async-stripe`, and 1 relation of a part inside · [`rust/Cargo.toml:8`](../../../rust/Cargo.toml#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__forms("crate forms · library"):::this
  outside_service__service_stripe[/"payment service Stripe"/]
  crate__forms --> outside_service__service_stripe
  classDef this stroke-width:3px
```

## Inside

This part has 3 parts inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  subgraph crate__forms ["crate forms · library"]
    crate__forms__billing["module billing"]
    crate__forms__forms["module forms"]
    crate__forms__not["module not"]
  end
  crate__forms__billing --> outside_service__service_stripe
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `forms::billing`](forms/billing.md) · Uses the payment service. · uses 1, used by 0
- [module `forms::forms`](forms/forms.md) · The forms that count. · uses 0, used by 0
- [module `forms::not`](forms/not.md) · The forms that do not count. · uses 0, used by 0
