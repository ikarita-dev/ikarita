---
type: Part
title: "folder app/services"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `.`](../../@root.md) › [folder `app`](../app.md) › folder `app/services`

# folder `app/services`

- Kind: folder
- Code: [`app/services/care_advisor.rb`](../../../../../app/services/care_advisor.rb)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [AI service `OpenAI`](../../../outside-service/service-openai.md) · approximate · 1 relation of a part inside · [`app/services/care_advisor.rb:3`](../../../../../app/services/care_advisor.rb#L3)
- [web address `hub.sensorly.dev`](../../../outside-service/web-address-sensorly.dev.md) · approximate · 1 relation of a part inside · [`app/services/sensor_hub.rb:4`](../../../../../app/services/sensor_hub.rb#L4)
- [web address `api.skyfacts.dev`](../../../outside-service/web-address-skyfacts.dev.md) · approximate · 1 relation of a part inside · [`app/services/weather_client.rb:3`](../../../../../app/services/weather_client.rb#L3)

## Used by

- [Rails jobs `app/jobs`](jobs.md) · approximate · 1 relation of a part inside · [`app/jobs/water_plants_job.rb:4`](../../../../../app/jobs/water_plants_job.rb#L4)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__jobs["Rails jobs jobs"]
  ruby_app___Aroot__app__services["folder services"]:::this
  outside_service__service_openai[/"AI service OpenAI"/]:::outside
  outside_service__web_address_sensorly_Ddev[/"web address hub.sensorly.dev"/]:::outside
  outside_service__web_address_skyfacts_Ddev[/"web address api.skyfacts.dev"/]:::outside
  ruby_app___Aroot__app__jobs -.-> ruby_app___Aroot__app__services
  ruby_app___Aroot__app__services -.-> outside_service__service_openai
  ruby_app___Aroot__app__services -.-> outside_service__web_address_sensorly_Ddev
  ruby_app___Aroot__app__services -.-> outside_service__web_address_skyfacts_Ddev
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 3 parts inside, 4 related parts outside and 4 relations.

```mermaid
flowchart TB
  ruby_app___Aroot__app__jobs["Rails jobs jobs"]:::outside
  outside_service__service_openai[/"AI service OpenAI"/]:::outside
  outside_service__web_address_sensorly_Ddev[/"web address hub.sensorly.dev"/]:::outside
  outside_service__web_address_skyfacts_Ddev[/"web address api.skyfacts.dev"/]:::outside
  subgraph ruby_app___Aroot__app__services ["folder services"]
    ruby_app___Aroot__app__services__care_Uadvisor_T2erb["Ruby file care_advisor.rb"]
    ruby_app___Aroot__app__services__sensor_Uhub_T2erb["Ruby file sensor_hub.rb"]
    ruby_app___Aroot__app__services__weather_Uclient_T2erb["Ruby file weather_client.rb"]
  end
  ruby_app___Aroot__app__services__care_Uadvisor_T2erb -.-> outside_service__service_openai
  ruby_app___Aroot__app__services__sensor_Uhub_T2erb -.-> outside_service__web_address_sensorly_Ddev
  ruby_app___Aroot__app__services__weather_Uclient_T2erb -.-> outside_service__web_address_skyfacts_Ddev
  ruby_app___Aroot__app__jobs -.-> ruby_app___Aroot__app__services__weather_Uclient_T2erb
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `app/services/care_advisor.rb`](services/care_advisor~2erb.md) · Asks an AI model how to care for a plant. · uses 1, used by 0
- [Ruby file `app/services/sensor_hub.rb`](services/sensor_hub~2erb.md) · Lists the sensors of the hub. · uses 1, used by 0
- [Ruby file `app/services/weather_client.rb`](services/weather_client~2erb.md) · Reads the forecast of the next day. · uses 1, used by 1
