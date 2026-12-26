---
type: Map
title: "Map of this repository"
description: "The map of the architecture of this repository, made from its code by ikarita."
x-ikarita-format: "1"
x-ikarita-version: "0.0.0"
---

# Map of this repository

ikarita writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `ikarita map`. Each part has a page. This page shows the parts at the top of the repository.

## What the map did not look for

- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- cron jobs of the server: no file of the repository declares them
- entry points of frameworks with no pattern
- functions and classes that a signal, a plugin or a name in a string gives
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

2 of 8 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [folder `agent`](python-app/@root/agent.md) · [`agent/answer.py`](../../agent/answer.py)
- [folder `tools`](python-app/@root/tools.md) · [`tools/search.py`](../../tools/search.py)

## The top of the repository

The top of the repository has 6 parts and 5 relations.

```mermaid
flowchart TB
  data_store__database_qdrant[("Qdrant database Qdrant")]
  python_app___Aroot("MCP server reading-agent · binary")
  outside_service__service_anthropic[/"AI service Anthropic"/]
  outside_service__service_hugging_face[/"AI service Hugging Face"/]
  outside_service__service_openai[/"AI service OpenAI"/]
  outside_service__service_s3[/"object storage S3 storage"/]
  python_app___Aroot --> data_store__database_qdrant
  python_app___Aroot --> outside_service__service_anthropic
  python_app___Aroot --> outside_service__service_hugging_face
  python_app___Aroot --> outside_service__service_openai
  python_app___Aroot --> outside_service__service_s3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores and the outside services are in the last rows.

### Row 1

- [MCP server `reading-agent`](python-app/@root.md) · binary · Answers questions about the books of a library. · uses 5, used by 0

### Row 2

- [Qdrant database `Qdrant`](data-store/database-qdrant.md) · Qdrant database. · uses 0, used by 1

### Row 3

- [AI service `Anthropic`](outside-service/service-anthropic.md) · AI service. · uses 0, used by 1
- [AI service `Hugging Face`](outside-service/service-hugging-face.md) · AI service. · uses 0, used by 1
- [AI service `OpenAI`](outside-service/service-openai.md) · AI service. · uses 0, used by 1
- [object storage `S3 storage`](outside-service/service-s3.md) · Object storage. · uses 0, used by 1
