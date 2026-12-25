---
type: Part
title: "e-mail server SMTP"
description: "E-mail server."
x-ikarita-format: "1"
---

[Map](../README.md) › e-mail server `SMTP`

# e-mail server `SMTP`

- Kind: e-mail server
- Role: outside service
- Code: [`Cargo.toml:10`](../../../Cargo.toml#L10)

## Used for

`notice-board ›`

- [module `notice-board::mail`](../crate/notice-board/mail.md): Tells a person by e-mail that a notice has an answer. Package `lettre`.

## What it does

- Package: `lettre ^0.11 in Cargo.toml`
- Variable that these files read: `SMTP_HOST`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [crate `notice-board`](../crate/notice-board.md) · exact · package `lettre`, and 1 relation of a part inside · [`Cargo.toml:10`](../../../Cargo.toml#L10)

## Neighbours

```mermaid
flowchart TB
  crate__notice_board("crate notice-board · binary")
  outside_service__service_smtp[/"e-mail server SMTP"/]:::this
  crate__notice_board --> outside_service__service_smtp
  classDef this stroke-width:3px
```
