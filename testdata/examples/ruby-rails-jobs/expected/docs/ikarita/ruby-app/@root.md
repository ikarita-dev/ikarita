---
type: Part
title: "Rails app ."
description: "The app that waters the plants of a greenhouse."
x-ikarita-format: "1"
---

[Map](../README.md) › Rails app `.`

# Rails app `.`

- Kind: Rails app
- Output: website
- Code: [`config/application.rb`](../../../config/application.rb)
- Tags: `rails`
- Module: `Greenhouse`

## What it does

> The app that waters the plants of a greenhouse.

## Entry points and pages

- REST `GET /plants` · [Ruby file `app/controllers/plants_controller.rb`](@root/app/controllers/plants_controller~2erb.md) · [`app/controllers/plants_controller.rb:3`](../../../app/controllers/plants_controller.rb#L3)
- REST `GET /plants/:id` · [Ruby file `app/controllers/plants_controller.rb`](@root/app/controllers/plants_controller~2erb.md) · [`app/controllers/plants_controller.rb:7`](../../../app/controllers/plants_controller.rb#L7)
- REST `POST /api/readings` · [Ruby file `app/controllers/api/readings_controller.rb`](@root/app/controllers/api/readings_controller~2erb.md) · [`app/controllers/api/readings_controller.rb:4`](../../../app/controllers/api/readings_controller.rb#L4)

## Uses

- [AI service `OpenAI`](../outside-service/service-openai.md) · approximate · 1 relation of a part inside · [`app/services/care_advisor.rb:3`](../../../app/services/care_advisor.rb#L3)
- [analytics service `PostHog`](../outside-service/service-posthog.md) · exact · package `posthog-js`, and 1 relation of a part inside · [`config/importmap.rb:6`](../../../config/importmap.rb#L6)
- [web address `hub.sensorly.dev`](../outside-service/web-address-sensorly.dev.md) · approximate · 1 relation of a part inside · [`app/services/sensor_hub.rb:4`](../../../app/services/sensor_hub.rb#L4)
- [web address `api.skyfacts.dev`](../outside-service/web-address-skyfacts.dev.md) · approximate · 1 relation of a part inside · [`app/services/weather_client.rb:3`](../../../app/services/weather_client.rb#L3)

## Used by

- [recurring task `clear_solid_queue_finished_jobs`](../job/recurring-task-clear_solid_queue_finished_jobs.md) · exact · runs `SolidQueue::Job.clear_finished_in_batches(sleep_between_batches: 0.3)` · [`config/recurring.yml:16`](../../../config/recurring.yml#L16)
- [recurring task `water_plants`](../job/recurring-task-water_plants.md) · exact · 1 relation of a part inside · [`config/recurring.yml:7`](../../../config/recurring.yml#L7)
- [whenever job `1.day, at: "4:30 am"`](../job/whenever-job-1.day~2c~20at~3a~20~224~3a30~20am~22.md) · exact · runs `runner "Plant.archive_dead"` · [`config/schedule.rb:2`](../../../config/schedule.rb#L2)

## Neighbours

```mermaid
flowchart TB
  job__recurring_task_clear_Usolid_Uqueue_Ufinished_Ujobs>"recurring task clear_solid_queue_finished_jobs"]
  job__recurring_task_water_Uplants>"recurring task water_plants"]
  ruby_app___Aroot("Rails app . · website"):::this
  outside_service__service_openai[/"AI service OpenAI"/]
  outside_service__service_posthog[/"analytics service PostHog"/]
  outside_service__web_address_sensorly_Ddev[/"web address hub.sensorly.dev"/]
  outside_service__web_address_skyfacts_Ddev[/"web address api.skyfacts.dev"/]
  job__whenever_job_1_Dday_T2c_T20at_T3a_T20_T224_T3a30_T20am_T22>"whenever job 1.day, at: #34;4:30 am#34;"]
  job__recurring_task_clear_Usolid_Uqueue_Ufinished_Ujobs --> ruby_app___Aroot
  job__recurring_task_water_Uplants --> ruby_app___Aroot
  ruby_app___Aroot -.-> outside_service__service_openai
  ruby_app___Aroot --> outside_service__service_posthog
  ruby_app___Aroot -.-> outside_service__web_address_sensorly_Ddev
  ruby_app___Aroot -.-> outside_service__web_address_skyfacts_Ddev
  job__whenever_job_1_Dday_T2c_T20at_T3a_T20_T224_T3a30_T20am_T22 --> ruby_app___Aroot
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 5 related parts outside and 6 relations.

```mermaid
flowchart TB
  job__recurring_task_water_Uplants>"recurring task water_plants"]:::outside
  outside_service__service_openai[/"AI service OpenAI"/]:::outside
  outside_service__service_posthog[/"analytics service PostHog"/]:::outside
  outside_service__web_address_sensorly_Ddev[/"web address hub.sensorly.dev"/]:::outside
  outside_service__web_address_skyfacts_Ddev[/"web address api.skyfacts.dev"/]:::outside
  subgraph ruby_app___Aroot ["Rails app . · website"]
    ruby_app___Aroot__config["settings config"]
    ruby_app___Aroot__app["folder app"]
  end
  ruby_app___Aroot__config --> ruby_app___Aroot__app
  job__recurring_task_water_Uplants --> ruby_app___Aroot__app
  ruby_app___Aroot__app -.-> outside_service__service_openai
  ruby_app___Aroot__app --> outside_service__service_posthog
  ruby_app___Aroot__app -.-> outside_service__web_address_sensorly_Ddev
  ruby_app___Aroot__app -.-> outside_service__web_address_skyfacts_Ddev
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [settings `config`](@root/config.md) · Settings: files `3 .rb, 1 .yml`. · uses 1, used by 0

### Row 2

- [folder `app`](@root/app.md) · No description yet. · uses 4, used by 2
