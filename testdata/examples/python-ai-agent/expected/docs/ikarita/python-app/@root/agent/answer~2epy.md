---
type: Part
title: "Python file agent/answer.py"
description: "Writes the answer with the pages that the search found."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [MCP server `reading-agent`](../../@root.md) › [folder `agent`](../agent.md) › Python file `agent/answer.py`

# Python file `agent/answer.py`

- Kind: Python file
- Code: [`agent/answer.py`](../../../../../agent/answer.py)

## What it does

> Writes the answer with the pages that the search found.

## Entry points and pages

None.

## Uses

- [AI service `Anthropic`](../../../outside-service/service-anthropic.md) · exact · package `anthropic` · [`agent/answer.py:3`](../../../../../agent/answer.py#L3)
- [AI service `OpenAI`](../../../outside-service/service-openai.md) · exact · package `langchain-openai` · [`agent/answer.py:4`](../../../../../agent/answer.py#L4)

## Used by

- [Python file `server.py`](../server~2epy.md) · exact · import · [`server.py:5`](../../../../../server.py#L5)

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__agent__answer_T2epy["Python file answer.py"]:::this
  python_app___Aroot__server_T2epy["Python file server.py"]:::outside
  outside_service__service_anthropic[/"AI service Anthropic"/]:::outside
  outside_service__service_openai[/"AI service OpenAI"/]:::outside
  python_app___Aroot__agent__answer_T2epy --> outside_service__service_anthropic
  python_app___Aroot__agent__answer_T2epy --> outside_service__service_openai
  python_app___Aroot__server_T2epy --> python_app___Aroot__agent__answer_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
