---
type: Part
title: "Python file web/postcards/pictures.py"
description: "Asks a model of another company to crop a picture."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [FastAPI app `web`](../../web.md) › [folder `web/postcards`](../postcards.md) › Python file `web/postcards/pictures.py`

# Python file `web/postcards/pictures.py`

- Kind: Python file
- Code: [`web/postcards/pictures.py`](../../../../../web/postcards/pictures.py)

## What it does

> Asks a model of another company to crop a picture.

## Entry points and pages

None.

## Uses

- [Flask app `cropper`](../../cropper.md) · approximate · address `http://localhost:8200/crop` · [`web/postcards/pictures.py:10`](../../../../../web/postcards/pictures.py#L10)
- [AI service `OpenAI`](../../../outside-service/service-openai.md) · exact · package `openai` · [`web/postcards/pictures.py:3`](../../../../../web/postcards/pictures.py#L3)
- [chat service `Telegram`](../../../outside-service/service-telegram.md) · approximate · address `api.telegram.org` · [`web/postcards/pictures.py:9`](../../../../../web/postcards/pictures.py#L9)
- [web address `models.small-lab.dev`](../../../outside-service/web-address-small-lab.dev.md) · approximate · address `models.small-lab.dev` · [`web/postcards/pictures.py:5`](../../../../../web/postcards/pictures.py#L5)

## Used by

- [Python file `web/postcards/main.py`](main~2epy.md) · exact · import · [`web/postcards/main.py:8`](../../../../../web/postcards/main.py#L8)

## Addresses to check

- `/cards`

## Neighbours

```mermaid
flowchart TB
  python_app__cropper("Flask app cropper · website"):::outside
  python_app__web__postcards__main_T2epy["Python file main.py"]
  python_app__web__postcards__pictures_T2epy["Python file pictures.py"]:::this
  outside_service__service_openai[/"AI service OpenAI"/]:::outside
  outside_service__service_telegram[/"chat service Telegram"/]:::outside
  outside_service__web_address_small_lab_Ddev[/"web address models.small-lab.dev"/]:::outside
  python_app__web__postcards__main_T2epy --> python_app__web__postcards__pictures_T2epy
  python_app__web__postcards__pictures_T2epy -.-> python_app__cropper
  python_app__web__postcards__pictures_T2epy --> outside_service__service_openai
  python_app__web__postcards__pictures_T2epy -.-> outside_service__service_telegram
  python_app__web__postcards__pictures_T2epy -.-> outside_service__web_address_small_lab_Ddev
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
