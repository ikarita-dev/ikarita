---
type: Part
title: "Go package tools/mailer/send"
description: "Package send sends the daily mail."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `tools/mailer`](../tools-mailer.md) › Go package `tools/mailer/send`

# Go package `tools/mailer/send`

- Kind: Go package
- Output: library
- Code: [`tools/mailer/send/send.go`](../../../../tools/mailer/send/send.go)

## What it does

> Package send sends the daily mail.

## Entry points and pages

None.

## Uses

- [email service `SendGrid`](../../outside-service/service-sendgrid.md) · exact · package `github.com/sendgrid/sendgrid-go` · [`tools/mailer/send/send.go:7`](../../../../tools/mailer/send/send.go#L7)

## Used by

- [Go package `tools/mailer`](@root.md) · exact · Go import · [`tools/mailer/main.go:4`](../../../../tools/mailer/main.go#L4)

## Neighbours

```mermaid
flowchart TB
  go_module__tools_mailer___Aroot[["Go package . · binary"]]
  go_module__tools_mailer__send[["Go package send · library"]]:::this
  outside_service__service_sendgrid[/"email service SendGrid"/]:::outside
  go_module__tools_mailer___Aroot --> go_module__tools_mailer__send
  go_module__tools_mailer__send --> outside_service__service_sendgrid
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
