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
- Code: [`web/package.json:8`](../../../web/package.json#L8)

## Used for

`web › src ›`

- [TypeScript file `web/src/mail.ts`](../js-app/web/src/mail~2ets.md): Sends the mail of an order. Package `nodemailer`.

## What it does

- Package: `nodemailer ^6.9.14 in web/package.json`
- Variable that these files read: `SMTP_HOST`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [Vite website `web`](../js-app/web.md) · exact · package `nodemailer`, and 1 relation of a part inside · [`web/package.json:8`](../../../web/package.json#L8)

## Neighbours

```mermaid
flowchart TB
  js_app__web("Vite website web")
  outside_service__service_smtp[/"e-mail server SMTP"/]:::this
  js_app__web --> outside_service__service_smtp
  classDef this stroke-width:3px
```
