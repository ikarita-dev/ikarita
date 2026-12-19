---
type: Part
title: "Rails jobs app/jobs"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `.`](../../@root.md) › [folder `app`](../app.md) › Rails jobs `app/jobs`

# Rails jobs `app/jobs`

- Kind: Rails jobs
- Code: [`app/jobs/application_job.rb`](../../../../../app/jobs/application_job.rb)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [folder `app/services`](services.md) · approximate · 1 relation of a part inside · [`app/jobs/water_plants_job.rb:4`](../../../../../app/jobs/water_plants_job.rb#L4)

Indirect: 3 more parts, through the parts above.

## Used by

- [recurring task `water_plants`](../../../job/recurring-task-water_plants.md) · exact · 1 relation of a part inside · [`config/recurring.yml:7`](../../../../../config/recurring.yml#L7)

## Neighbours

```mermaid
flowchart TB
  job__recurring_task_water_Uplants>"recurring task water_plants"]:::outside
  ruby_app___Aroot__app__jobs["Rails jobs jobs"]:::this
  ruby_app___Aroot__app__services["folder services"]
  job__recurring_task_water_Uplants --> ruby_app___Aroot__app__jobs
  ruby_app___Aroot__app__jobs -.-> ruby_app___Aroot__app__services
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  job__recurring_task_water_Uplants>"recurring task water_plants"]:::outside
  ruby_app___Aroot__app__services["folder services"]:::outside
  subgraph ruby_app___Aroot__app__jobs ["Rails jobs jobs"]
    ruby_app___Aroot__app__jobs__application_Ujob_T2erb["Ruby file application_job.rb"]
    ruby_app___Aroot__app__jobs__water_Uplants_Ujob_T2erb["Ruby file water_plants_job.rb"]
  end
  job__recurring_task_water_Uplants --> ruby_app___Aroot__app__jobs__water_Uplants_Ujob_T2erb
  ruby_app___Aroot__app__jobs__water_Uplants_Ujob_T2erb -.-> ruby_app___Aroot__app__services
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `app/jobs/application_job.rb`](jobs/application_job~2erb.md) · No description in the code. · uses 0, used by 0
- [Ruby file `app/jobs/water_plants_job.rb`](jobs/water_plants_job~2erb.md) · Waters each plant that the forecast says is dry. · uses 1, used by 1
