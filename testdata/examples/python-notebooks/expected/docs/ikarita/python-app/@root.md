---
type: Part
title: "Python notebooks ."
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../README.md) › Python notebooks `.`

# Python notebooks `.`

- Kind: Python notebooks
- Output: binary
- Code: [`requirements.txt`](../../../requirements.txt)
- Tags: `pandas`

## What it does

No description yet.

Not on the map: 2 built files.

## Entry points and pages

None.

## Uses

- [content folder `data`](../data-store/content-folder-data.md) · approximate · reads `data`, 1 relation of a part inside · [`01_count_birds.ipynb:37`](../../../01_count_birds.ipynb#L37)
- [AI service `OpenAI`](../outside-service/service-openai.md) · exact · package `openai`, and 1 relation of a part inside · [`requirements.txt:2`](../../../requirements.txt#L2)
- [web address `api.bird-names.dev`](../outside-service/web-address-bird-names.dev.md) · approximate · 1 relation of a part inside · [`02_ask_a_model.ipynb:53`](../../../02_ask_a_model.ipynb#L53)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_data[("content folder data")]
  python_app___Aroot("Python notebooks . · binary"):::this
  outside_service__service_openai[/"AI service OpenAI"/]
  outside_service__web_address_bird_names_Ddev[/"web address api.bird-names.dev"/]
  python_app___Aroot -.-> data_store__content_folder_data
  python_app___Aroot --> outside_service__service_openai
  python_app___Aroot -.-> outside_service__web_address_bird_names_Ddev
  classDef this stroke-width:3px
```

## Inside

This part has 4 parts inside, 3 related parts outside and 4 relations.

```mermaid
flowchart TB
  data_store__content_folder_data[("content folder data")]:::outside
  outside_service__service_openai[/"AI service OpenAI"/]:::outside
  outside_service__web_address_bird_names_Ddev[/"web address api.bird-names.dev"/]:::outside
  subgraph python_app___Aroot ["Python notebooks . · binary"]
    python_app___Aroot__lib["folder lib"]
    python_app___Aroot__01_Ucount_Ubirds_T2eipynb["notebook 01_count_birds.ipynb"]
    python_app___Aroot__02_Uask_Ua_Umodel_T2eipynb["notebook 02_ask_a_model.ipynb"]
    python_app___Aroot__03_Uonly_Utext_T2eipynb["notebook 03_only_text.ipynb"]
  end
  python_app___Aroot__01_Ucount_Ubirds_T2eipynb -.-> data_store__content_folder_data
  python_app___Aroot__01_Ucount_Ubirds_T2eipynb --> python_app___Aroot__lib
  python_app___Aroot__02_Uask_Ua_Umodel_T2eipynb --> outside_service__service_openai
  python_app___Aroot__02_Uask_Ua_Umodel_T2eipynb -.-> outside_service__web_address_bird_names_Ddev
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [notebook `01_count_birds.ipynb`](@root/01_count_birds~2eipynb.md) · Count the birds · uses 2, used by 0
- [notebook `02_ask_a_model.ipynb`](@root/02_ask_a_model~2eipynb.md) · Ask a model · uses 2, used by 0
- [notebook `03_only_text.ipynb`](@root/03_only_text~2eipynb.md) · A last page with no code and no title. · uses 0, used by 0

### Row 2

- [folder `lib`](@root/lib.md) · No description yet. · uses 0, used by 1
