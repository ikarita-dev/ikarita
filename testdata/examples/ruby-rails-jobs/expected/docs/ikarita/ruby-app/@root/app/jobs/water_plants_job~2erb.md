---
type: Part
title: "Ruby file app/jobs/water_plants_job.rb"
description: "Waters each plant that the forecast says is dry."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails jobs `app/jobs`](../jobs.md) › Ruby file `app/jobs/water_plants_job.rb`

# Ruby file `app/jobs/water_plants_job.rb`

- Kind: Ruby file
- Code: [`app/jobs/water_plants_job.rb`](../../../../../../app/jobs/water_plants_job.rb)
- Base class: `ApplicationJob`

## What it does

> Waters each plant that the forecast says is dry.

## Entry points and pages

None.

## Uses

- [folder `app/services`](../services.md) · approximate · 1 relation of a part inside · [`app/jobs/water_plants_job.rb:4`](../../../../../../app/jobs/water_plants_job.rb#L4)

## Used by

- [recurring task `water_plants`](../../../../job/recurring-task-water_plants.md) · exact · runs `WaterPlantsJob` · [`config/recurring.yml:7`](../../../../../../config/recurring.yml#L7)

## Neighbours

```mermaid
flowchart TB
  job__recurring_task_water_Uplants>"recurring task water_plants"]:::outside
  ruby_app___Aroot__app__jobs__water_Uplants_Ujob_T2erb["Ruby file water_plants_job.rb"]:::this
  ruby_app___Aroot__app__services["folder services"]:::outside
  job__recurring_task_water_Uplants --> ruby_app___Aroot__app__jobs__water_Uplants_Ujob_T2erb
  ruby_app___Aroot__app__jobs__water_Uplants_Ujob_T2erb -.-> ruby_app___Aroot__app__services
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
