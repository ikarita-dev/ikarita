---
type: Part
title: "Python file herbarium/stories.py"
description: "Writes the story of a plant with a prompt from the folder prompts."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [FastAPI app `herbarium`](../../@root.md) › [folder `herbarium`](../herbarium.md) › Python file `herbarium/stories.py`

# Python file `herbarium/stories.py`

- Kind: Python file
- Code: [`herbarium/stories.py`](../../../../../herbarium/stories.py)

## What it does

> Writes the story of a plant with a prompt from the folder prompts.

## Entry points and pages

None.

## Uses

- [content folder `herbarium/prompts`](../../../data-store/content-folder-herbarium~2fprompts.md) · approximate · reads `herbarium/prompts` · [`herbarium/stories.py:10`](../../../../../herbarium/stories.py#L10)
- [AI service `OpenAI`](../../../outside-service/service-openai.md) · exact · package `openai` · [`herbarium/stories.py:4`](../../../../../herbarium/stories.py#L4)

## Used by

- [Python file `herbarium/main.py`](main~2epy.md) · exact · import · [`herbarium/main.py:4`](../../../../../herbarium/main.py#L4)

## Addresses to check

- `/plants/{name}/story`

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_herbarium_T2fprompts[("content folder herbarium/prompts")]:::outside
  python_app___Aroot__herbarium__main_T2epy["Python file main.py"]
  python_app___Aroot__herbarium__stories_T2epy["Python file stories.py"]:::this
  outside_service__service_openai[/"AI service OpenAI"/]:::outside
  python_app___Aroot__herbarium__main_T2epy --> python_app___Aroot__herbarium__stories_T2epy
  python_app___Aroot__herbarium__stories_T2epy -.-> data_store__content_folder_herbarium_T2fprompts
  python_app___Aroot__herbarium__stories_T2epy --> outside_service__service_openai
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
