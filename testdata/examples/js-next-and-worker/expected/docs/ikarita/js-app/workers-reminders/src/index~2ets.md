---
type: Part
title: "TypeScript file workers/reminders/src/index.ts"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Worker `workers/reminders`](../../workers-reminders.md) › [folder `workers/reminders/src`](../src.md) › TypeScript file `workers/reminders/src/index.ts`

# TypeScript file `workers/reminders/src/index.ts`

- Kind: TypeScript file
- Code: [`workers/reminders/src/index.ts`](../../../../../workers/reminders/src/index.ts)

## What it does

No description yet.

## Entry points and pages

- Worker `scheduled` · [`workers/reminders/src/index.ts:4`](../../../../../workers/reminders/src/index.ts#L4)

## Uses

- [library `packages/mail`](../../packages-mail.md) · exact · 1 relation of a part inside · [`workers/reminders/src/index.ts:2`](../../../../../workers/reminders/src/index.ts#L2)
- [TypeScript file `workers/reminders/src/waiting.ts`](waiting~2ets.md) · exact · import · [`workers/reminders/src/index.ts:1`](../../../../../workers/reminders/src/index.ts#L1)

## Used by

- [cron trigger `reminders`](../../../job/cron-trigger-reminders.md) · exact · runs `scheduled` · [`workers/reminders/wrangler.jsonc:5`](../../../../../workers/reminders/wrangler.jsonc#L5)

## Neighbours

```mermaid
flowchart TB
  job__cron_trigger_reminders>"cron trigger reminders"]:::outside
  js_app__packages_mail("library packages/mail"):::outside
  js_app__workers_reminders__src__index_T2ets["TypeScript file index.ts"]:::this
  js_app__workers_reminders__src__waiting_T2ets["TypeScript file waiting.ts"]
  job__cron_trigger_reminders --> js_app__workers_reminders__src__index_T2ets
  js_app__workers_reminders__src__index_T2ets --> js_app__packages_mail
  js_app__workers_reminders__src__index_T2ets --> js_app__workers_reminders__src__waiting_T2ets
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
