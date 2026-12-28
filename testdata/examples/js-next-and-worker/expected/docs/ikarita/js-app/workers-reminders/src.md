---
type: Part
title: "folder workers/reminders/src"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Worker `workers/reminders`](../workers-reminders.md) › folder `workers/reminders/src`

# folder `workers/reminders/src`

- Kind: folder
- Code: [`workers/reminders/src/index.ts`](../../../../workers/reminders/src/index.ts)

## What it does

No description yet.

## Entry points and pages

- Worker `scheduled` · [TypeScript file `workers/reminders/src/index.ts`](src/index~2ets.md) · [`workers/reminders/src/index.ts:4`](../../../../workers/reminders/src/index.ts#L4)

## Uses

- [library `packages/mail`](../packages-mail.md) · exact · 1 relation of a part inside · [`workers/reminders/src/index.ts:2`](../../../../workers/reminders/src/index.ts#L2)

## Used by

- [cron trigger `reminders`](../../job/cron-trigger-reminders.md) · exact · 1 relation of a part inside · [`workers/reminders/wrangler.jsonc:5`](../../../../workers/reminders/wrangler.jsonc#L5)

## Neighbours

```mermaid
flowchart TB
  job__cron_trigger_reminders>"cron trigger reminders"]:::outside
  js_app__packages_mail("library packages/mail"):::outside
  js_app__workers_reminders__src["folder src"]:::this
  job__cron_trigger_reminders --> js_app__workers_reminders__src
  js_app__workers_reminders__src --> js_app__packages_mail
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 2 related parts outside and 3 relations.

```mermaid
flowchart TB
  job__cron_trigger_reminders>"cron trigger reminders"]:::outside
  js_app__packages_mail("library packages/mail"):::outside
  subgraph js_app__workers_reminders__src ["folder src"]
    js_app__workers_reminders__src__index_T2ets["TypeScript file index.ts"]
    js_app__workers_reminders__src__waiting_T2ets["TypeScript file waiting.ts"]
  end
  job__cron_trigger_reminders --> js_app__workers_reminders__src__index_T2ets
  js_app__workers_reminders__src__index_T2ets --> js_app__packages_mail
  js_app__workers_reminders__src__index_T2ets --> js_app__workers_reminders__src__waiting_T2ets
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `workers/reminders/src/index.ts`](src/index~2ets.md) · No description yet. · uses 2, used by 1

### Row 2

- [TypeScript file `workers/reminders/src/waiting.ts`](src/waiting~2ets.md) · No description yet. · uses 0, used by 1
