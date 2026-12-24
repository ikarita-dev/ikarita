---
type: Part
title: "Django views boats/views.py"
description: "Shows one boat."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Django project `ferry`](../../@root.md) › [Django app `boats`](../boats.md) › Django views `boats/views.py`

# Django views `boats/views.py`

- Kind: Django views
- Code: [`boats/views.py`](../../../../../boats/views.py)

## What it does

> Shows one boat.

## Entry points and pages

- REST `GET /boats/<slug:name>/` · [`boats/views.py:6`](../../../../../boats/views.py#L6)
- REST `PATCH /boats/<slug:name>/` · [`boats/views.py:6`](../../../../../boats/views.py#L6)

## Uses

None.

## Used by

- [Django URLs `boats/urls.py`](urls~2epy.md) · exact · import · [`boats/urls.py:4`](../../../../../boats/urls.py#L4)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__boats__urls_T2epy["Django URLs urls.py"]
  python_app___Aroot__boats__views_T2epy["Django views views.py"]:::this
  python_app___Aroot__boats__urls_T2epy --> python_app___Aroot__boats__views_T2epy
  classDef this stroke-width:3px
```
