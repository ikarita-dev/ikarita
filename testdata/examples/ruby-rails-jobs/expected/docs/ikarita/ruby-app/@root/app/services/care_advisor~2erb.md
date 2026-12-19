---
type: Part
title: "Ruby file app/services/care_advisor.rb"
description: "Asks an AI model how to care for a plant."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [folder `app/services`](../services.md) › Ruby file `app/services/care_advisor.rb`

# Ruby file `app/services/care_advisor.rb`

- Kind: Ruby file
- Code: [`app/services/care_advisor.rb`](../../../../../../app/services/care_advisor.rb)

## What it does

> Asks an AI model how to care for a plant.

## Entry points and pages

None.

## Uses

- [AI service `OpenAI`](../../../../outside-service/service-openai.md) · approximate · address `api.openai.com` · [`app/services/care_advisor.rb:3`](../../../../../../app/services/care_advisor.rb#L3)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__services__care_Uadvisor_T2erb["Ruby file care_advisor.rb"]:::this
  outside_service__service_openai[/"AI service OpenAI"/]:::outside
  ruby_app___Aroot__app__services__care_Uadvisor_T2erb -.-> outside_service__service_openai
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
