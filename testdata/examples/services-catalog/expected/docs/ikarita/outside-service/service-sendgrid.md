---
type: Part
title: "email service SendGrid"
description: "Email service."
x-ikarita-format: "1"
---

[Map](../README.md) › email service `SendGrid`

# email service `SendGrid`

- Kind: email service
- Role: outside service
- Code: [`tools/mailer/send/send.go:7`](../../../tools/mailer/send/send.go#L7)

## Used for

`tools/mailer ›`

- [Go package `tools/mailer/send`](../go-module/tools-mailer/send.md): Package send sends the daily mail. Package `github.com/sendgrid/sendgrid-go`.

## What it does

- Package: `github.com/sendgrid/sendgrid-go v3.16.0+incompatible in tools/mailer/go.mod`
- Variable that these files read: `SENDGRID_API_KEY`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [Go module `tools/mailer`](../go-module/tools-mailer.md) · exact · 1 relation of a part inside · [`tools/mailer/send/send.go:7`](../../../tools/mailer/send/send.go#L7)

## Neighbours

```mermaid
flowchart TB
  go_module__tools_mailer{{"Go module tools/mailer"}}
  outside_service__service_sendgrid[/"email service SendGrid"/]:::this
  go_module__tools_mailer --> outside_service__service_sendgrid
  classDef this stroke-width:3px
```
