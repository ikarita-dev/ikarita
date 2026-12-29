---
type: Map
title: "Map of this repository"
description: "The map of the architecture of this repository, made from its code by ikarita."
x-ikarita-format: "1"
x-ikarita-version: "0.0.0"
---

# Map of this repository

ikarita writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `ikarita map`. Each part has a page. This page shows the parts at the top of the repository.

## The path of a request

In [Rails app `.`](ruby-app/@root.md):

- The way in: [routes `config/routes.rb`](ruby-app/@root/config/routes~2erb.md) · URLs: 3
- The code that answers: [Rails controllers `app/controllers`](ruby-app/@root/app/controllers.md)
- The data: [Rails models `app/models`](ruby-app/@root/app/models.md)

## Addresses to check

A page with the section "Addresses to check" names the addresses that can use its file: check them after a change of it. An address that uses it only through a gem, or through an object that the code does not name, is not in this list.

## What the map did not look for

- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- constants that Ruby finds through an ancestor or by a name in a string
- database packages that do not name their engine
  - [`app/models/application_record.rb:1`](../../app/models/application_record.rb#L1)
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the tables of a Rails app with no db/schema.rb and no db/structure.sql
  - [`config/application.rb`](../../config/application.rb)
- which code of a Rails app reads a table, and which code writes it

## Descriptions

11 of 23 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [JavaScript file `app/javascript/controllers/reading_controller.js`](ruby-app/@root/app/javascript/controllers/reading_controller~2ejs.md) · [`app/javascript/controllers/reading_controller.js`](../../app/javascript/controllers/reading_controller.js)
- [browser code `app/javascript`](ruby-app/@root/app/javascript.md) · [`app/javascript/application.js`](../../app/javascript/application.js)
- [Ruby file `app/controllers/application_controller.rb`](ruby-app/@root/app/controllers/application_controller~2erb.md) · [`app/controllers/application_controller.rb`](../../app/controllers/application_controller.rb)
- [Ruby file `app/jobs/application_job.rb`](ruby-app/@root/app/jobs/application_job~2erb.md) · [`app/jobs/application_job.rb`](../../app/jobs/application_job.rb)
- [Ruby file `app/models/application_record.rb`](ruby-app/@root/app/models/application_record~2erb.md) · [`app/models/application_record.rb`](../../app/models/application_record.rb)
- [folder `app`](ruby-app/@root/app.md) · [`app/controllers/api/readings_controller.rb`](../../app/controllers/api/readings_controller.rb)
- [Rails controllers `app/controllers`](ruby-app/@root/app/controllers.md) · [`app/controllers/api/readings_controller.rb`](../../app/controllers/api/readings_controller.rb)
- [folder `app/controllers/api`](ruby-app/@root/app/controllers/api.md) · [`app/controllers/api/readings_controller.rb`](../../app/controllers/api/readings_controller.rb)
- [Rails jobs `app/jobs`](ruby-app/@root/app/jobs.md) · [`app/jobs/application_job.rb`](../../app/jobs/application_job.rb)
- [Rails models `app/models`](ruby-app/@root/app/models.md) · [`app/models/application_record.rb`](../../app/models/application_record.rb)
- [folder `app/services`](ruby-app/@root/app/services.md) · [`app/services/care_advisor.rb`](../../app/services/care_advisor.rb)

## The top of the repository

The top of the repository has 8 parts and 7 relations.

```mermaid
flowchart TB
  job__recurring_task_clear_Usolid_Uqueue_Ufinished_Ujobs>"recurring task clear_solid_queue_finished_jobs"]
  job__recurring_task_water_Uplants>"recurring task water_plants"]
  ruby_app___Aroot("Rails app . · website")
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
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores and the outside services are in the last rows. The jobs are in the first rows.

### Row 1

- [recurring task `clear_solid_queue_finished_jobs`](job/recurring-task-clear_solid_queue_finished_jobs.md) · Recurring task. · uses 1, used by 0
- [recurring task `water_plants`](job/recurring-task-water_plants.md) · Recurring task. · uses 1, used by 0
- [whenever job `1.day, at: "4:30 am"`](job/whenever-job-1.day~2c~20at~3a~20~224~3a30~20am~22.md) · Whenever job. · uses 1, used by 0

### Row 2

- [Rails app `.`](ruby-app/@root.md) · website · The app that waters the plants of a greenhouse. · uses 4, used by 3

### Row 3

- [AI service `OpenAI`](outside-service/service-openai.md) · AI service. · uses 0, used by 1
- [analytics service `PostHog`](outside-service/service-posthog.md) · Analytics service. · uses 0, used by 1
- [web address `hub.sensorly.dev`](outside-service/web-address-sensorly.dev.md) · Web address. · uses 0, used by 1
- [web address `api.skyfacts.dev`](outside-service/web-address-skyfacts.dev.md) · Web address. · uses 0, used by 1
