---
type: Part
title: "Ruby file app/services/weather_client.rb"
description: "Reads the forecast of the next day."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [folder `app/services`](../services.md) › Ruby file `app/services/weather_client.rb`

# Ruby file `app/services/weather_client.rb`

- Kind: Ruby file
- Code: [`app/services/weather_client.rb`](../../../../../../app/services/weather_client.rb)

## What it does

> Reads the forecast of the next day.

## Entry points and pages

None.

## Uses

- [web address `api.skyfacts.dev`](../../../../outside-service/web-address-skyfacts.dev.md) · approximate · address `api.skyfacts.dev` · [`app/services/weather_client.rb:3`](../../../../../../app/services/weather_client.rb#L3)

## Used by

- [Rails jobs `app/jobs`](../jobs.md) · approximate · 1 relation of a part inside · [`app/jobs/water_plants_job.rb:4`](../../../../../../app/jobs/water_plants_job.rb#L4)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__services__weather_Uclient_T2erb["Ruby file weather_client.rb"]:::this
  ruby_app___Aroot__app__jobs["Rails jobs jobs"]:::outside
  outside_service__web_address_skyfacts_Ddev[/"web address api.skyfacts.dev"/]:::outside
  ruby_app___Aroot__app__services__weather_Uclient_T2erb -.-> outside_service__web_address_skyfacts_Ddev
  ruby_app___Aroot__app__jobs -.-> ruby_app___Aroot__app__services__weather_Uclient_T2erb
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
