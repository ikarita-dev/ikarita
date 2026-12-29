---
type: Map
title: "Map of this repository"
description: "The map of the architecture of this repository, made from its code by ikarita."
x-ikarita-format: "1"
x-ikarita-version: "0.0.0"
---

# Map of this repository

ikarita writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `ikarita map`. Each part has a page. This page shows the parts at the top of the repository.

## Addresses to check

A page with the section "Addresses to check" names the addresses that can use its file: check them after a change of it. This list can miss an address. The map does not follow a call through the middleware of an app, a method of an object whose type the code does not say, or a function that a library calls.

## What the map did not look for

- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- content folders that the code names by a path that is not a fixed text
  - [`herbarium/stories.py:15`](../../herbarium/stories.py#L15)
- cron jobs of the server: no file of the repository declares them
- entry points of frameworks with no pattern
- functions and classes that a signal, a plugin or a name in a string gives
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tables that only a job or a command uses
- tests, examples, benchmarks and build scripts
- the program that starts a FastAPI app: no file of the repository names it
  - [`herbarium/main.py:6`](../../herbarium/main.py#L6)

## Descriptions

1 of 6 parts has no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [folder `herbarium`](python-app/@root/herbarium.md) · [`herbarium/__init__.py`](../../herbarium/__init__.py)

## The top of the repository

The top of the repository has 5 parts and 4 relations.

```mermaid
flowchart TB
  data_store__content_folder_data[("content folder data")]
  data_store__content_folder_herbarium_T2fprompts[("content folder herbarium/prompts")]
  data_store__content_folder_models[("content folder models")]
  python_app___Aroot("FastAPI app herbarium · website")
  outside_service__service_openai[/"AI service OpenAI"/]
  python_app___Aroot -.-> data_store__content_folder_data
  python_app___Aroot -.-> data_store__content_folder_herbarium_T2fprompts
  python_app___Aroot -.-> data_store__content_folder_models
  python_app___Aroot --> outside_service__service_openai
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores and the outside services are in the last rows.

### Row 1

- [FastAPI app `herbarium`](python-app/@root.md) · website · Names a plant from a photo and tells its story. · uses 4, used by 0

### Row 2

- [content folder `data`](data-store/content-folder-data.md) · Content folder: files `1 .csv`. · uses 0, used by 1
- [content folder `herbarium/prompts`](data-store/content-folder-herbarium~2fprompts.md) · Content folder: files `2 .md`. · uses 0, used by 1
- [content folder `models`](data-store/content-folder-models.md) · Content folder: files `1 .joblib`. · uses 0, used by 1

### Row 3

- [AI service `OpenAI`](outside-service/service-openai.md) · AI service. · uses 0, used by 1
