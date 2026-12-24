---
type: Part
title: "notebook 02_ask_a_model.ipynb"
description: "Ask a model"
x-ikarita-format: "1"
---

[Map](../../README.md) › [Python notebooks `.`](../@root.md) › notebook `02_ask_a_model.ipynb`

# notebook `02_ask_a_model.ipynb`

- Kind: notebook
- Code: [`02_ask_a_model.ipynb`](../../../../02_ask_a_model.ipynb)

## What it does

> Ask a model

## Entry points and pages

None.

## Uses

- [AI service `OpenAI`](../../outside-service/service-openai.md) · exact · package `openai` · [`02_ask_a_model.ipynb:17`](../../../../02_ask_a_model.ipynb#L17)
- [web address `api.bird-names.dev`](../../outside-service/web-address-bird-names.dev.md) · approximate · address `api.bird-names.dev` · [`02_ask_a_model.ipynb:53`](../../../../02_ask_a_model.ipynb#L53)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__02_Uask_Ua_Umodel_T2eipynb["notebook 02_ask_a_model.ipynb"]:::this
  outside_service__service_openai[/"AI service OpenAI"/]:::outside
  outside_service__web_address_bird_names_Ddev[/"web address api.bird-names.dev"/]:::outside
  python_app___Aroot__02_Uask_Ua_Umodel_T2eipynb --> outside_service__service_openai
  python_app___Aroot__02_Uask_Ua_Umodel_T2eipynb -.-> outside_service__web_address_bird_names_Ddev
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
