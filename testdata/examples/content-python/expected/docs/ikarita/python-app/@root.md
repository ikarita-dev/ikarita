---
type: Part
title: "FastAPI app herbarium"
description: "Names a plant from a photo and tells its story."
x-ikarita-format: "1"
---

[Map](../README.md) › FastAPI app `herbarium`

# FastAPI app `herbarium`

- Kind: FastAPI app
- Output: website
- Code: [`pyproject.toml`](../../../pyproject.toml)
- Tags: `fastapi`, `pandas`

## What it does

The `description` in `pyproject.toml`: Names a plant from a photo and tells its story.

## Entry points and pages

- REST `GET /plants/{name}/story` · [Python file `herbarium/main.py`](@root/herbarium/main~2epy.md) · [`herbarium/main.py:10`](../../../herbarium/main.py#L10)
- REST `POST /plants` · [Python file `herbarium/main.py`](@root/herbarium/main~2epy.md) · [`herbarium/main.py:15`](../../../herbarium/main.py#L15)

## Uses

- [content folder `data`](../data-store/content-folder-data.md) · approximate · reads `data`, 1 relation of a part inside · [`herbarium/names.py:8`](../../../herbarium/names.py#L8)
- [content folder `herbarium/prompts`](../data-store/content-folder-herbarium~2fprompts.md) · approximate · reads `herbarium/prompts`, 1 relation of a part inside · [`herbarium/stories.py:10`](../../../herbarium/stories.py#L10)
- [content folder `models`](../data-store/content-folder-models.md) · approximate · reads `models`, 1 relation of a part inside · [`herbarium/names.py:7`](../../../herbarium/names.py#L7)
- [AI service `OpenAI`](../outside-service/service-openai.md) · exact · package `openai`, and 1 relation of a part inside · [`pyproject.toml:4`](../../../pyproject.toml#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_data[("content folder data")]
  data_store__content_folder_herbarium_T2fprompts[("content folder herbarium/prompts")]
  data_store__content_folder_models[("content folder models")]
  python_app___Aroot("FastAPI app herbarium · website"):::this
  outside_service__service_openai[/"AI service OpenAI"/]
  python_app___Aroot -.-> data_store__content_folder_data
  python_app___Aroot -.-> data_store__content_folder_herbarium_T2fprompts
  python_app___Aroot -.-> data_store__content_folder_models
  python_app___Aroot --> outside_service__service_openai
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 4 related parts outside and 4 relations.

```mermaid
flowchart TB
  data_store__content_folder_data[("content folder data")]:::outside
  data_store__content_folder_herbarium_T2fprompts[("content folder herbarium/prompts")]:::outside
  data_store__content_folder_models[("content folder models")]:::outside
  outside_service__service_openai[/"AI service OpenAI"/]:::outside
  subgraph python_app___Aroot ["FastAPI app herbarium · website"]
    python_app___Aroot__herbarium["folder herbarium"]
  end
  python_app___Aroot__herbarium -.-> data_store__content_folder_data
  python_app___Aroot__herbarium -.-> data_store__content_folder_herbarium_T2fprompts
  python_app___Aroot__herbarium -.-> data_store__content_folder_models
  python_app___Aroot__herbarium --> outside_service__service_openai
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `herbarium`](@root/herbarium.md) · No description yet. · uses 4, used by 0
