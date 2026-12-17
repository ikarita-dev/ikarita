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
- Code: [`app/package.json:9`](../../../app/package.json#L9)

## What it does

- Package: `resend ^4.0.0 in app/package.json`
- Variable that these files read: `RESEND_API_KEY`
- Host: `api.resend.com`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- What the app uses this service for.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.
- Whether the code calls this address in production. The map found the address as a text in the code.

## Uses

None.

## Used by

- [command-line program `app`](../js-app/app.md) · exact · package `resend`, and 1 relation of a part inside · [`app/package.json:9`](../../../app/package.json#L9)

## Neighbours

```mermaid
flowchart TB
  js_app__app("command-line program app")
  outside_service__service_resend[/"email service Resend"/]:::this
  js_app__app --> outside_service__service_resend
  classDef this stroke-width:3px
```
