---
type: Part
title: "folder packages/mail/src"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [library `packages/mail`](../packages-mail.md) › folder `packages/mail/src`

# folder `packages/mail/src`

- Kind: folder
- Code: [`packages/mail/src/index.ts`](../../../../packages/mail/src/index.ts)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [email service `Resend`](../../outside-service/service-resend.md) · exact · 1 relation of a part inside · [`packages/mail/src/index.ts:1`](../../../../packages/mail/src/index.ts#L1)

## Used by

- [Worker `workers/reminders`](../workers-reminders.md) · exact · 1 relation of a part inside · [`workers/reminders/src/index.ts:2`](../../../../workers/reminders/src/index.ts#L2)

## Neighbours

```mermaid
flowchart TB
  js_app__workers_reminders("Worker workers/reminders"):::outside
  js_app__packages_mail__src["folder src"]:::this
  outside_service__service_resend[/"email service Resend"/]:::outside
  js_app__workers_reminders --> js_app__packages_mail__src
  js_app__packages_mail__src --> outside_service__service_resend
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  js_app__workers_reminders("Worker workers/reminders"):::outside
  outside_service__service_resend[/"email service Resend"/]:::outside
  subgraph js_app__packages_mail__src ["folder src"]
    js_app__packages_mail__src__index_T2ets["TypeScript file index.ts"]
  end
  js_app__workers_reminders --> js_app__packages_mail__src__index_T2ets
  js_app__packages_mail__src__index_T2ets --> outside_service__service_resend
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `packages/mail/src/index.ts`](src/index~2ets.md) · No description yet. · uses 1, used by 1
