---
type: Part
title: "recurring task water_plants"
description: "Recurring task."
x-ikarita-format: "1"
---

[Map](../README.md) › recurring task `water_plants`

# recurring task `water_plants`

- Kind: recurring task
- Role: job
- Code: [`config/recurring.yml:7`](../../../config/recurring.yml#L7)

## What it does

- Schedule: `every day at 6am`
- Class: `WaterPlantsJob`
- Environment: `development`
- Environment: `production`
- Schedule file: [`config/recurring.yml`](../../../config/recurring.yml)

## Not known from the code

- Whether this schedule runs in production. A deploy can change it.
- Why the app needs this job, beyond what the description of the part that it runs says.
- What happens when the job fails.
- How important it is for the people who use the app.

## Uses

- [Rails app `.`](../ruby-app/@root.md) · exact · 1 relation of a part inside · [`config/recurring.yml:7`](../../../config/recurring.yml#L7)

Indirect: 4 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  job__recurring_task_water_Uplants>"recurring task water_plants"]:::this
  ruby_app___Aroot("Rails app . · website")
  job__recurring_task_water_Uplants --> ruby_app___Aroot
  classDef this stroke-width:3px
```
