---
type: Part
title: "Django URLs docs/urls.py"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Django project `shop`](../../@root.md) › [Django app `docs`](../docs.md) › Django URLs `docs/urls.py`

# Django URLs `docs/urls.py`

- Kind: Django URLs
- Code: [`docs/urls.py`](../../../../../docs/urls.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [Django views `docs/views.py`](views~2epy.md) · exact · import · [`docs/urls.py:1`](../../../../../docs/urls.py#L1)

## Used by

- [folder `config`](../config.md) · approximate · 1 relation of a part inside · [`config/urls.py:7`](../../../../../config/urls.py#L7)

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__docs__urls_T2epy["Django URLs urls.py"]:::this
  python_app___Aroot__docs__views_T2epy["Django views views.py"]
  python_app___Aroot__config["folder config"]:::outside
  python_app___Aroot__docs__urls_T2epy --> python_app___Aroot__docs__views_T2epy
  python_app___Aroot__config -.-> python_app___Aroot__docs__urls_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
