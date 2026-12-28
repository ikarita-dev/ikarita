---
type: Part
title: "Worker workers/reminders"
description: "Sends a reminder for each repair that waits for its owner. Runs each morning."
x-ikarita-format: "1"
---

[Map](../README.md) › Worker `workers/reminders`

# Worker `workers/reminders`

- Kind: Worker
- Code: [`workers/reminders/package.json`](../../../workers/reminders/package.json)
- Tags: `drizzle-orm`

## What it does

The `description` in `package.json`: Sends a reminder for each repair that waits for its owner. Runs each morning.

## Entry points and pages

- Worker `scheduled` · [TypeScript file `workers/reminders/src/index.ts`](workers-reminders/src/index~2ets.md) · [`workers/reminders/src/index.ts:4`](../../../workers/reminders/src/index.ts#L4)

## Uses

- [library `packages/mail`](packages-mail.md) · exact · package dependency, and 1 relation of a part inside · [`workers/reminders/package.json:6`](../../../workers/reminders/package.json#L6)

Indirect: 1 more part, through the parts above.

## Used by

- [cron trigger `reminders`](../job/cron-trigger-reminders.md) · exact · 1 relation of a part inside · [`workers/reminders/wrangler.jsonc:5`](../../../workers/reminders/wrangler.jsonc#L5)

## Neighbours

```mermaid
flowchart TB
  job__cron_trigger_reminders>"cron trigger reminders"]
  js_app__packages_mail("library packages/mail")
  js_app__workers_reminders("Worker workers/reminders"):::this
  job__cron_trigger_reminders --> js_app__workers_reminders
  js_app__workers_reminders --> js_app__packages_mail
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  job__cron_trigger_reminders>"cron trigger reminders"]:::outside
  js_app__packages_mail("library packages/mail"):::outside
  subgraph js_app__workers_reminders ["Worker workers/reminders"]
    js_app__workers_reminders__src["folder src"]
  end
  job__cron_trigger_reminders --> js_app__workers_reminders__src
  js_app__workers_reminders__src --> js_app__packages_mail
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `workers/reminders/src`](workers-reminders/src.md) · No description yet. · uses 1, used by 1
