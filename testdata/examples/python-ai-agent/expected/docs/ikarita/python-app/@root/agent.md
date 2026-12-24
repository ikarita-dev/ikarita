---
type: Part
title: "folder agent"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [MCP server `reading-agent`](../@root.md) › folder `agent`

# folder `agent`

- Kind: folder
- Code: [`agent/answer.py`](../../../../agent/answer.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [AI service `Anthropic`](../../outside-service/service-anthropic.md) · exact · 1 relation of a part inside · [`agent/answer.py:3`](../../../../agent/answer.py#L3)
- [AI service `Hugging Face`](../../outside-service/service-hugging-face.md) · exact · 1 relation of a part inside · [`agent/embed.py:5`](../../../../agent/embed.py#L5)
- [AI service `OpenAI`](../../outside-service/service-openai.md) · exact · 1 relation of a part inside · [`agent/answer.py:4`](../../../../agent/answer.py#L4)
- [object storage `S3 storage`](../../outside-service/service-s3.md) · exact · 1 relation of a part inside · [`agent/store.py:5`](../../../../agent/store.py#L5)

## Used by

- [Python file `server.py`](server~2epy.md) · exact · 1 relation of a part inside · [`server.py:5`](../../../../server.py#L5)
- [folder `tools`](tools.md) · exact · 1 relation of a part inside · [`tools/search.py:5`](../../../../tools/search.py#L5)

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__server_T2epy["Python file server.py"]
  python_app___Aroot__agent["folder agent"]:::this
  python_app___Aroot__tools["folder tools"]
  outside_service__service_anthropic[/"AI service Anthropic"/]:::outside
  outside_service__service_hugging_face[/"AI service Hugging Face"/]:::outside
  outside_service__service_openai[/"AI service OpenAI"/]:::outside
  outside_service__service_s3[/"object storage S3 storage"/]:::outside
  python_app___Aroot__server_T2epy --> python_app___Aroot__agent
  python_app___Aroot__agent --> outside_service__service_anthropic
  python_app___Aroot__agent --> outside_service__service_hugging_face
  python_app___Aroot__agent --> outside_service__service_openai
  python_app___Aroot__agent --> outside_service__service_s3
  python_app___Aroot__tools --> python_app___Aroot__agent
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 3 parts inside, 6 related parts outside and 6 relations.

```mermaid
flowchart TB
  python_app___Aroot__server_T2epy["Python file server.py"]:::outside
  python_app___Aroot__tools["folder tools"]:::outside
  outside_service__service_anthropic[/"AI service Anthropic"/]:::outside
  outside_service__service_hugging_face[/"AI service Hugging Face"/]:::outside
  outside_service__service_openai[/"AI service OpenAI"/]:::outside
  outside_service__service_s3[/"object storage S3 storage"/]:::outside
  subgraph python_app___Aroot__agent ["folder agent"]
    python_app___Aroot__agent__answer_T2epy["Python file answer.py"]
    python_app___Aroot__agent__embed_T2epy["Python file embed.py"]
    python_app___Aroot__agent__store_T2epy["Python file store.py"]
  end
  python_app___Aroot__agent__answer_T2epy --> outside_service__service_anthropic
  python_app___Aroot__agent__answer_T2epy --> outside_service__service_openai
  python_app___Aroot__agent__embed_T2epy --> outside_service__service_hugging_face
  python_app___Aroot__agent__store_T2epy --> outside_service__service_s3
  python_app___Aroot__server_T2epy --> python_app___Aroot__agent__answer_T2epy
  python_app___Aroot__tools --> python_app___Aroot__agent__embed_T2epy
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `agent/answer.py`](agent/answer~2epy.md) · Writes the answer with the pages that the search found. · uses 2, used by 1
- [Python file `agent/embed.py`](agent/embed~2epy.md) · Turns a page into numbers. · uses 1, used by 1
- [Python file `agent/store.py`](agent/store~2epy.md) · Keeps the scans of the pages. · uses 1, used by 0
