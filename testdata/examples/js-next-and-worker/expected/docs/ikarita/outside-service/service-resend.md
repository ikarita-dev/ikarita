---
type: Part
title: "email service Resend"
description: "Email service."
x-ikarita-format: "1"
---

[Map](../README.md) › email service `Resend`

# email service `Resend`

- Kind: email service
- Role: outside service
- Code: [`packages/mail/package.json:1`](../../../packages/mail/package.json#L1)

## Used for

`@bike-desk/mail › src ›`

- [TypeScript file `packages/mail/src/index.ts`](../js-app/packages-mail/src/index~2ets.md): No description yet. Package `resend`.

## What it does

- Package: `resend ^6.0.0 in packages/mail/package.json`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [library `packages/mail`](../js-app/packages-mail.md) · exact · package `resend`, and 1 relation of a part inside · [`packages/mail/package.json:1`](../../../packages/mail/package.json#L1)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  js_app__packages_mail("library packages/mail")
  outside_service__service_resend[/"email service Resend"/]:::this
  js_app__packages_mail --> outside_service__service_resend
  classDef this stroke-width:3px
```
