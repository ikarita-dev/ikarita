---
type: Part
title: "module notice-board::mail"
description: "Tells a person by e-mail that a notice has an answer."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `notice-board`](../notice-board.md) › module `notice-board::mail`

# module `notice-board::mail`

- Kind: module
- Code: [`src/mail.rs`](../../../../src/mail.rs)

## What it does

> Tells a person by e-mail that a notice has an answer.

## Entry points and pages

None.

## Uses

- [e-mail server `SMTP`](../../outside-service/service-smtp.md) · exact · package `lettre` · [`src/mail.rs:3`](../../../../src/mail.rs#L3)

## Used by

- [module `notice-board::pages`](pages.md) · approximate · path in the code · [`src/pages/mod.rs:41`](../../../../src/pages/mod.rs#L41)

## Addresses to check

- `/notices/{id}/answers`

## Neighbours

```mermaid
flowchart TB
  crate__notice_board__mail["module mail"]:::this
  crate__notice_board__pages["module pages"]
  outside_service__service_smtp[/"e-mail server SMTP"/]:::outside
  crate__notice_board__mail --> outside_service__service_smtp
  crate__notice_board__pages -.-> crate__notice_board__mail
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
