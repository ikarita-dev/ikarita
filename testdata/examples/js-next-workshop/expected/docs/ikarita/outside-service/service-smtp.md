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
- Code: [`package.json:9`](../../../package.json#L9)

## Used for

`bike-workshop › lib ›`

- [TypeScript file `lib/mail.ts`](../js-app/@root/lib/mail~2ets.md): The e-mail that says that a bike is ready. Package `nodemailer`.

## What it does

- Package: `nodemailer ^7.0.0 in package.json`
- Variable that these files read: `SMTP_URL`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [Next.js app `bike-workshop`](../js-app/@root.md) · exact · package `nodemailer`, and 1 relation of a part inside · [`package.json:9`](../../../package.json#L9)

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot("Next.js app bike-workshop · website")
  outside_service__service_smtp[/"e-mail server SMTP"/]:::this
  js_app___Aroot --> outside_service__service_smtp
  classDef this stroke-width:3px
```
