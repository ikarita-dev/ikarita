---
type: Part
title: "Python file herbarium/main.py"
description: "Answers the questions about the plants."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [FastAPI app `herbarium`](../../@root.md) › [folder `herbarium`](../herbarium.md) › Python file `herbarium/main.py`

# Python file `herbarium/main.py`

- Kind: Python file
- Code: [`herbarium/main.py`](../../../../../herbarium/main.py)

## What it does

> Answers the questions about the plants.

## Entry points and pages

- REST `GET /plants/{name}/story` · [`herbarium/main.py:10`](../../../../../herbarium/main.py#L10)
- REST `POST /plants` · [`herbarium/main.py:15`](../../../../../herbarium/main.py#L15)

## Uses

- [Python file `herbarium/names.py`](names~2epy.md) · exact · import · [`herbarium/main.py:4`](../../../../../herbarium/main.py#L4)
- [Python file `herbarium/stories.py`](stories~2epy.md) · exact · import · [`herbarium/main.py:4`](../../../../../herbarium/main.py#L4)

Indirect: 5 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__herbarium__main_T2epy["Python file main.py"]:::this
  python_app___Aroot__herbarium__names_T2epy["Python file names.py"]
  python_app___Aroot__herbarium__stories_T2epy["Python file stories.py"]
  python_app___Aroot__herbarium__main_T2epy --> python_app___Aroot__herbarium__names_T2epy
  python_app___Aroot__herbarium__main_T2epy --> python_app___Aroot__herbarium__stories_T2epy
  classDef this stroke-width:3px
```
