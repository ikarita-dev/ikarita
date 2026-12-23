---
type: Part
title: "Python file agent/embed.py"
description: "Turns a page into numbers."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [MCP server `reading-agent`](../../@root.md) › [folder `agent`](../agent.md) › Python file `agent/embed.py`

# Python file `agent/embed.py`

- Kind: Python file
- Code: [`agent/embed.py`](../../../../../agent/embed.py)

## What it does

> Turns a page into numbers.

## Entry points and pages

None.

## Uses

- [AI service `Hugging Face`](../../../outside-service/service-hugging-face.md) · exact · package `transformers` · [`agent/embed.py:5`](../../../../../agent/embed.py#L5)

## Used by

- [folder `tools`](../tools.md) · exact · 1 relation of a part inside · [`tools/search.py:5`](../../../../../tools/search.py#L5)

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__agent__embed_T2epy["Python file embed.py"]:::this
  python_app___Aroot__tools["folder tools"]:::outside
  outside_service__service_hugging_face[/"AI service Hugging Face"/]:::outside
  python_app___Aroot__agent__embed_T2epy --> outside_service__service_hugging_face
  python_app___Aroot__tools --> python_app___Aroot__agent__embed_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
