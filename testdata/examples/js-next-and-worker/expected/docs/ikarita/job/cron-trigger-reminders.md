---
type: Part
title: "cron trigger reminders"
description: "Cron trigger."
x-ikarita-format: "1"
---

[Map](../README.md) › cron trigger `reminders`

# cron trigger `reminders`

- Kind: cron trigger
- Role: job
- Code: [`workers/reminders/wrangler.jsonc:5`](../../../workers/reminders/wrangler.jsonc#L5)

## What it does

- Schedule (UTC): `0 7 * * *`
- Worker: `reminders`
- Wrangler file: [`workers/reminders/wrangler.jsonc`](../../../workers/reminders/wrangler.jsonc)

## Not known from the code

- Whether this schedule runs in production. A deploy can change it.
- Why the app needs this job, beyond what the description of the part that it runs says.
- What happens when the job fails.
- How important it is for the people who use the app.

## Uses

- [Worker `workers/reminders`](../js-app/workers-reminders.md) · exact · 1 relation of a part inside · [`workers/reminders/wrangler.jsonc:5`](../../../workers/reminders/wrangler.jsonc#L5)

Indirect: 2 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  job__cron_trigger_reminders>"cron trigger reminders"]:::this
  js_app__workers_reminders("Worker workers/reminders")
  job__cron_trigger_reminders --> js_app__workers_reminders
  classDef this stroke-width:3px
```
