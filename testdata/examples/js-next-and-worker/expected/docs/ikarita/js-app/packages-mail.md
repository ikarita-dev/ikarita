---
type: Part
title: "library packages/mail"
description: "Sends one e-mail with Resend."
x-ikarita-format: "1"
---

[Map](../README.md) › library `packages/mail`

# library `packages/mail`

- Kind: library
- Code: [`packages/mail/package.json`](../../../packages/mail/package.json)

## What it does

The `description` in `package.json`: Sends one e-mail with Resend.

## Entry points and pages

None.

## Uses

- [email service `Resend`](../outside-service/service-resend.md) · exact · package `resend`, and 1 relation of a part inside · [`packages/mail/package.json:1`](../../../packages/mail/package.json#L1)

## Used by

- [Worker `workers/reminders`](workers-reminders.md) · exact · package dependency, and 1 relation of a part inside · [`workers/reminders/package.json:6`](../../../workers/reminders/package.json#L6)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  js_app__packages_mail("library packages/mail"):::this
  js_app__workers_reminders("Worker workers/reminders")
  outside_service__service_resend[/"email service Resend"/]
  js_app__packages_mail --> outside_service__service_resend
  js_app__workers_reminders --> js_app__packages_mail
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  js_app__workers_reminders("Worker workers/reminders"):::outside
  outside_service__service_resend[/"email service Resend"/]:::outside
  subgraph js_app__packages_mail ["library packages/mail"]
    js_app__packages_mail__src["folder src"]
  end
  js_app__workers_reminders --> js_app__packages_mail__src
  js_app__packages_mail__src --> outside_service__service_resend
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `packages/mail/src`](packages-mail/src.md) · No description yet. · uses 1, used by 1
