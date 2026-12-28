---
type: Part
title: "TypeScript file packages/mail/src/index.ts"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [library `packages/mail`](../../packages-mail.md) › [folder `packages/mail/src`](../src.md) › TypeScript file `packages/mail/src/index.ts`

# TypeScript file `packages/mail/src/index.ts`

- Kind: TypeScript file
- Code: [`packages/mail/src/index.ts`](../../../../../packages/mail/src/index.ts)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [email service `Resend`](../../../outside-service/service-resend.md) · exact · package `resend` · [`packages/mail/src/index.ts:1`](../../../../../packages/mail/src/index.ts#L1)

## Used by

- [Worker `workers/reminders`](../../workers-reminders.md) · exact · 1 relation of a part inside · [`workers/reminders/src/index.ts:2`](../../../../../workers/reminders/src/index.ts#L2)

## Neighbours

```mermaid
flowchart TB
  js_app__workers_reminders("Worker workers/reminders"):::outside
  js_app__packages_mail__src__index_T2ets["TypeScript file index.ts"]:::this
  outside_service__service_resend[/"email service Resend"/]:::outside
  js_app__workers_reminders --> js_app__packages_mail__src__index_T2ets
  js_app__packages_mail__src__index_T2ets --> outside_service__service_resend
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
