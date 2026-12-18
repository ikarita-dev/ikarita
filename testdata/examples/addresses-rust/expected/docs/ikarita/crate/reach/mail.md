---
type: Part
title: "module reach::mail"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `reach`](../reach.md) › module `reach::mail`

# module `reach::mail`

- Kind: module
- Code: [`src/mail.rs`](../../../../src/mail.rs)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [email service `ZeptoMail`](../../outside-service/service-zeptomail.md) · approximate · address `api.zeptomail.eu`, address `api.zeptomail.com` · [`src/mail.rs:3`](../../../../src/mail.rs#L3)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__reach__mail["module mail"]:::this
  outside_service__service_zeptomail[/"email service ZeptoMail"/]:::outside
  crate__reach__mail -.-> outside_service__service_zeptomail
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
