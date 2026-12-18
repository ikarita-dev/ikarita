---
type: Part
title: "email service Postmark"
description: "Email service."
x-ikarita-format: "1"
---

[Map](../README.md) › email service `Postmark`

# email service `Postmark`

- Kind: email service
- Role: outside service
- Code: [`main.go:12`](../../../main.go#L12)

## Used for

`example.com/pay ›`

- [Go package `.`](../go-module/@root/@root.md): Command pay takes payments and sends the receipts. Address `api.postmarkapp.com`.

## What it does

- Host: `api.postmarkapp.com`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.
- Whether the code calls this address in production. The map found the address as a text in the code.

## Uses

None.

## Used by

- [Go module `example.com/pay`](../go-module/@root.md) · approximate · 1 relation of a part inside · [`main.go:12`](../../../main.go#L12)

## Neighbours

```mermaid
flowchart TB
  go_module___Aroot{{"Go module example.com/pay"}}
  outside_service__service_postmark[/"email service Postmark"/]:::this
  go_module___Aroot -.-> outside_service__service_postmark
  classDef this stroke-width:3px
```
