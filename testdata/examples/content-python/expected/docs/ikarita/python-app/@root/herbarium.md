---
type: Part
title: "folder herbarium"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [FastAPI app `herbarium`](../@root.md) › folder `herbarium`

# folder `herbarium`

- Kind: folder
- Code: [`herbarium/__init__.py`](../../../../herbarium/__init__.py)

## What it does

No description yet.

## Entry points and pages

- REST `GET /plants/{name}/story` · [Python file `herbarium/main.py`](herbarium/main~2epy.md) · [`herbarium/main.py:10`](../../../../herbarium/main.py#L10)
- REST `POST /plants` · [Python file `herbarium/main.py`](herbarium/main~2epy.md) · [`herbarium/main.py:15`](../../../../herbarium/main.py#L15)

## Uses

- [content folder `data`](../../data-store/content-folder-data.md) · approximate · reads `data`, 1 relation of a part inside · [`herbarium/names.py:8`](../../../../herbarium/names.py#L8)
- [content folder `herbarium/prompts`](../../data-store/content-folder-herbarium~2fprompts.md) · approximate · reads `herbarium/prompts`, 1 relation of a part inside · [`herbarium/stories.py:10`](../../../../herbarium/stories.py#L10)
- [content folder `models`](../../data-store/content-folder-models.md) · approximate · reads `models`, 1 relation of a part inside · [`herbarium/names.py:7`](../../../../herbarium/names.py#L7)
- [AI service `OpenAI`](../../outside-service/service-openai.md) · exact · 1 relation of a part inside · [`herbarium/stories.py:4`](../../../../herbarium/stories.py#L4)

## Used by

None.

## Addresses to check

- `main.py`: `/plants`, `/plants/{name}/story`
- `names.py`: `/plants`
- `stories.py`: `/plants/{name}/story`

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_data[("content folder data")]:::outside
  data_store__content_folder_herbarium_T2fprompts[("content folder herbarium/prompts")]:::outside
  data_store__content_folder_models[("content folder models")]:::outside
  python_app___Aroot__herbarium["folder herbarium"]:::this
  outside_service__service_openai[/"AI service OpenAI"/]:::outside
  python_app___Aroot__herbarium -.-> data_store__content_folder_data
  python_app___Aroot__herbarium -.-> data_store__content_folder_herbarium_T2fprompts
  python_app___Aroot__herbarium -.-> data_store__content_folder_models
  python_app___Aroot__herbarium --> outside_service__service_openai
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 4 parts inside, 4 related parts outside and 7 relations.

```mermaid
flowchart TB
  data_store__content_folder_data[("content folder data")]:::outside
  data_store__content_folder_herbarium_T2fprompts[("content folder herbarium/prompts")]:::outside
  data_store__content_folder_models[("content folder models")]:::outside
  outside_service__service_openai[/"AI service OpenAI"/]:::outside
  subgraph python_app___Aroot__herbarium ["folder herbarium"]
    python_app___Aroot__herbarium__config_T2epy["Python file config.py"]
    python_app___Aroot__herbarium__main_T2epy["Python file main.py"]
    python_app___Aroot__herbarium__names_T2epy["Python file names.py"]
    python_app___Aroot__herbarium__stories_T2epy["Python file stories.py"]
  end
  python_app___Aroot__herbarium__main_T2epy --> python_app___Aroot__herbarium__names_T2epy
  python_app___Aroot__herbarium__main_T2epy --> python_app___Aroot__herbarium__stories_T2epy
  python_app___Aroot__herbarium__names_T2epy -.-> data_store__content_folder_data
  python_app___Aroot__herbarium__names_T2epy -.-> data_store__content_folder_models
  python_app___Aroot__herbarium__names_T2epy --> python_app___Aroot__herbarium__config_T2epy
  python_app___Aroot__herbarium__stories_T2epy -.-> data_store__content_folder_herbarium_T2fprompts
  python_app___Aroot__herbarium__stories_T2epy --> outside_service__service_openai
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `herbarium/main.py`](herbarium/main~2epy.md) · Answers the questions about the plants. · uses 2, used by 0

### Row 2

- [Python file `herbarium/config.py`](herbarium/config~2epy.md) · Says where the files are. · uses 0, used by 1
- [Python file `herbarium/names.py`](herbarium/names~2epy.md) · Names a plant with the trained model. · uses 3, used by 1
- [Python file `herbarium/stories.py`](herbarium/stories~2epy.md) · Writes the story of a plant with a prompt from the folder prompts. · uses 2, used by 1
