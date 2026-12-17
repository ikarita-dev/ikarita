---
type: Part
title: "module reach::edge"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `reach`](../reach.md) › module `reach::edge`

# module `reach::edge`

- Kind: module
- Code: [`src/edge.rs`](../../../../src/edge.rs)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [chat service `Slack`](../../outside-service/service-slack.md) · approximate · address `hooks.slack.com` · [`src/edge.rs:8`](../../../../src/edge.rs#L8)
- [chat service `Telegram`](../../outside-service/service-telegram.md) · approximate · address `api.telegram.org` · [`src/edge.rs:4`](../../../../src/edge.rs#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__reach__edge["module edge"]:::this
  outside_service__service_slack[/"chat service Slack"/]:::outside
  outside_service__service_telegram[/"chat service Telegram"/]:::outside
  crate__reach__edge -.-> outside_service__service_slack
  crate__reach__edge -.-> outside_service__service_telegram
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
