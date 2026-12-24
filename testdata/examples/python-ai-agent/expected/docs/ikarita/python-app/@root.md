---
type: Part
title: "MCP server reading-agent"
description: "Answers questions about the books of a library."
x-ikarita-format: "1"
---

[Map](../README.md) › MCP server `reading-agent`

# MCP server `reading-agent`

- Kind: MCP server
- Output: binary
- Code: [`pyproject.toml`](../../../pyproject.toml)
- Tags: `langchain`, `mcp`, `transformers`

## What it does

The `description` in `pyproject.toml`: Answers questions about the books of a library.

Not on the map: 1 script.

## Entry points and pages

- MCP `tool ask` · [Python file `server.py`](@root/server~2epy.md) · [`server.py:12`](../../../server.py#L12)

## Uses

- [Qdrant database `Qdrant`](../data-store/database-qdrant.md) · exact · package `qdrant-client`, and 1 relation of a part inside · [`pyproject.toml:9`](../../../pyproject.toml#L9)
- [AI service `Anthropic`](../outside-service/service-anthropic.md) · exact · package `anthropic`, and 1 relation of a part inside · [`pyproject.toml:5`](../../../pyproject.toml#L5)
- [AI service `Hugging Face`](../outside-service/service-hugging-face.md) · exact · 1 relation of a part inside · [`agent/embed.py:5`](../../../agent/embed.py#L5)
- [AI service `OpenAI`](../outside-service/service-openai.md) · exact · package `langchain-openai`, and 1 relation of a part inside · [`pyproject.toml:7`](../../../pyproject.toml#L7)
- [object storage `S3 storage`](../outside-service/service-s3.md) · exact · package `boto3`, and 1 relation of a part inside · [`pyproject.toml:10`](../../../pyproject.toml#L10)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_qdrant[("Qdrant database Qdrant")]
  python_app___Aroot("MCP server reading-agent · binary"):::this
  outside_service__service_anthropic[/"AI service Anthropic"/]
  outside_service__service_hugging_face[/"AI service Hugging Face"/]
  outside_service__service_openai[/"AI service OpenAI"/]
  outside_service__service_s3[/"object storage S3 storage"/]
  python_app___Aroot --> data_store__database_qdrant
  python_app___Aroot --> outside_service__service_anthropic
  python_app___Aroot --> outside_service__service_hugging_face
  python_app___Aroot --> outside_service__service_openai
  python_app___Aroot --> outside_service__service_s3
  classDef this stroke-width:3px
```

## Inside

This part has 3 parts inside, 5 related parts outside and 8 relations.

```mermaid
flowchart TB
  data_store__database_qdrant[("Qdrant database Qdrant")]:::outside
  outside_service__service_anthropic[/"AI service Anthropic"/]:::outside
  outside_service__service_hugging_face[/"AI service Hugging Face"/]:::outside
  outside_service__service_openai[/"AI service OpenAI"/]:::outside
  outside_service__service_s3[/"object storage S3 storage"/]:::outside
  subgraph python_app___Aroot ["MCP server reading-agent · binary"]
    python_app___Aroot__server_T2epy["Python file server.py"]
    python_app___Aroot__agent["folder agent"]
    python_app___Aroot__tools["folder tools"]
  end
  python_app___Aroot__server_T2epy --> python_app___Aroot__agent
  python_app___Aroot__server_T2epy --> python_app___Aroot__tools
  python_app___Aroot__agent --> outside_service__service_anthropic
  python_app___Aroot__agent --> outside_service__service_hugging_face
  python_app___Aroot__agent --> outside_service__service_openai
  python_app___Aroot__agent --> outside_service__service_s3
  python_app___Aroot__tools --> data_store__database_qdrant
  python_app___Aroot__tools --> python_app___Aroot__agent
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `server.py`](@root/server~2epy.md) · The tools that a model can call. · uses 2, used by 0

### Row 2

- [folder `agent`](@root/agent.md) · No description yet. · uses 4, used by 2
- [folder `tools`](@root/tools.md) · No description yet. · uses 2, used by 1
