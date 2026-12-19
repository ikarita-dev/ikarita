---
type: Part
title: "recurring task clear_solid_queue_finished_jobs"
description: "Recurring task."
x-ikarita-format: "1"
---

[Map](../README.md) › recurring task `clear_solid_queue_finished_jobs`

# recurring task `clear_solid_queue_finished_jobs`

- Kind: recurring task
- Role: job
- Code: [`config/recurring.yml:16`](../../../config/recurring.yml#L16)

## What it does

- Schedule: `every hour at minute 12`
- Command: `SolidQueue::Job.clear_finished_in_batches(sleep_between_batches: 0.3)`
- Environment: `production`
- Schedule file: [`config/recurring.yml`](../../../config/recurring.yml)

## Not known from the code

- Whether this schedule runs in production. A deploy can change it.
- Why the app needs this job, beyond what the description of the part that it runs says.
- What happens when the job fails.
- How important it is for the people who use the app.

## Uses

- [Rails app `.`](../ruby-app/@root.md) · exact · runs `SolidQueue::Job.clear_finished_in_batches(sleep_between_batches: 0.3)` · [`config/recurring.yml:16`](../../../config/recurring.yml#L16)

Indirect: 4 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  job__recurring_task_clear_Usolid_Uqueue_Ufinished_Ujobs>"recurring task clear_solid_queue_finished_jobs"]:::this
  ruby_app___Aroot("Rails app . · website")
  job__recurring_task_clear_Usolid_Uqueue_Ufinished_Ujobs --> ruby_app___Aroot
  classDef this stroke-width:3px
```
