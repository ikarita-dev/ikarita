---
type: Part
title: "folder app"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Rails app `.`](../@root.md) › folder `app`

# folder `app`

- Kind: folder
- Code: [`app/controllers/api/readings_controller.rb`](../../../../app/controllers/api/readings_controller.rb)

## What it does

No description in the code.

## Entry points and pages

- REST `GET /plants` · [Ruby file `app/controllers/plants_controller.rb`](app/controllers/plants_controller~2erb.md) · [`app/controllers/plants_controller.rb:3`](../../../../app/controllers/plants_controller.rb#L3)
- REST `GET /plants/:id` · [Ruby file `app/controllers/plants_controller.rb`](app/controllers/plants_controller~2erb.md) · [`app/controllers/plants_controller.rb:7`](../../../../app/controllers/plants_controller.rb#L7)
- REST `POST /api/readings` · [Ruby file `app/controllers/api/readings_controller.rb`](app/controllers/api/readings_controller~2erb.md) · [`app/controllers/api/readings_controller.rb:4`](../../../../app/controllers/api/readings_controller.rb#L4)

## Uses

- [AI service `OpenAI`](../../outside-service/service-openai.md) · approximate · 1 relation of a part inside · [`app/services/care_advisor.rb:3`](../../../../app/services/care_advisor.rb#L3)
- [analytics service `PostHog`](../../outside-service/service-posthog.md) · exact · 1 relation of a part inside · [`app/javascript/application.js:3`](../../../../app/javascript/application.js#L3)
- [web address `hub.sensorly.dev`](../../outside-service/web-address-sensorly.dev.md) · approximate · 1 relation of a part inside · [`app/services/sensor_hub.rb:4`](../../../../app/services/sensor_hub.rb#L4)
- [web address `api.skyfacts.dev`](../../outside-service/web-address-skyfacts.dev.md) · approximate · 1 relation of a part inside · [`app/services/weather_client.rb:3`](../../../../app/services/weather_client.rb#L3)

## Used by

- [recurring task `water_plants`](../../job/recurring-task-water_plants.md) · exact · 1 relation of a part inside · [`config/recurring.yml:7`](../../../../config/recurring.yml#L7)

## Neighbours

```mermaid
flowchart TB
  job__recurring_task_water_Uplants>"recurring task water_plants"]:::outside
  ruby_app___Aroot__app["folder app"]:::this
  outside_service__service_openai[/"AI service OpenAI"/]:::outside
  outside_service__service_posthog[/"analytics service PostHog"/]:::outside
  outside_service__web_address_sensorly_Ddev[/"web address hub.sensorly.dev"/]:::outside
  outside_service__web_address_skyfacts_Ddev[/"web address api.skyfacts.dev"/]:::outside
  job__recurring_task_water_Uplants --> ruby_app___Aroot__app
  ruby_app___Aroot__app -.-> outside_service__service_openai
  ruby_app___Aroot__app --> outside_service__service_posthog
  ruby_app___Aroot__app -.-> outside_service__web_address_sensorly_Ddev
  ruby_app___Aroot__app -.-> outside_service__web_address_skyfacts_Ddev
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 5 parts inside, 5 related parts outside and 8 relations.

```mermaid
flowchart TB
  job__recurring_task_water_Uplants>"recurring task water_plants"]:::outside
  outside_service__service_openai[/"AI service OpenAI"/]:::outside
  outside_service__service_posthog[/"analytics service PostHog"/]:::outside
  outside_service__web_address_sensorly_Ddev[/"web address hub.sensorly.dev"/]:::outside
  outside_service__web_address_skyfacts_Ddev[/"web address api.skyfacts.dev"/]:::outside
  subgraph ruby_app___Aroot__app ["folder app"]
    ruby_app___Aroot__app__javascript["browser code javascript"]
    ruby_app___Aroot__app__controllers["Rails controllers controllers"]
    ruby_app___Aroot__app__jobs["Rails jobs jobs"]
    ruby_app___Aroot__app__models["Rails models models"]
    ruby_app___Aroot__app__services["folder services"]
  end
  ruby_app___Aroot__app__javascript -.-> ruby_app___Aroot__app__controllers
  ruby_app___Aroot__app__javascript --> outside_service__service_posthog
  job__recurring_task_water_Uplants --> ruby_app___Aroot__app__jobs
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__jobs -.-> ruby_app___Aroot__app__services
  ruby_app___Aroot__app__services -.-> outside_service__service_openai
  ruby_app___Aroot__app__services -.-> outside_service__web_address_sensorly_Ddev
  ruby_app___Aroot__app__services -.-> outside_service__web_address_skyfacts_Ddev
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [browser code `app/javascript`](app/javascript.md) · No description in the code. · uses 2, used by 0
- [Rails jobs `app/jobs`](app/jobs.md) · No description in the code. · uses 1, used by 1

### Row 2

- [Rails controllers `app/controllers`](app/controllers.md) · No description in the code. · uses 1, used by 1
- [Rails models `app/models`](app/models.md) · No description in the code. · uses 0, used by 1
- [folder `app/services`](app/services.md) · No description in the code. · uses 3, used by 1
