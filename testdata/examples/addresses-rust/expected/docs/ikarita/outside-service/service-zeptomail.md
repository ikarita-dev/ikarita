---
type: Part
title: "email service ZeptoMail"
description: "Email service."
x-ikarita-format: "1"
---

[Map](../README.md) › email service `ZeptoMail`

# email service `ZeptoMail`

- Kind: email service
- Role: outside service
- Code: [`src/mail.rs:4`](../../../src/mail.rs#L4)

## Used for

`reach ›`

- [module `reach::mail`](../crate/reach/mail.md): No description in the code. Address `api.zeptomail.eu`, address `api.zeptomail.com`.

## What it does

- Host: `api.zeptomail.com`
- Host: `api.zeptomail.eu`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.
- Whether the code calls this address in production. The map found the address as a text in the code.

## Uses

None.

## Used by

- [crate `reach`](../crate/reach.md) · approximate · 1 relation of a part inside · [`src/mail.rs:3`](../../../src/mail.rs#L3)

## Neighbours

```mermaid
flowchart TB
  crate__reach("crate reach · binary")
  outside_service__service_zeptomail[/"email service ZeptoMail"/]:::this
  crate__reach -.-> outside_service__service_zeptomail
  classDef this stroke-width:3px
```
