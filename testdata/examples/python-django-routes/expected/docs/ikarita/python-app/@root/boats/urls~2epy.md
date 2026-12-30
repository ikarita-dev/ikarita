---
type: Part
title: "Django URLs boats/urls.py"
description: "The addresses of the boats."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Django project `ferry`](../../@root.md) › [Django app `boats`](../boats.md) › Django URLs `boats/urls.py`

# Django URLs `boats/urls.py`

- Kind: Django URLs
- Code: [`boats/urls.py`](../../../../../boats/urls.py)

## What it does

> The addresses of the boats. The timetable is a function of another package.

## Entry points and pages

None.

## Uses

- [Django views `boats/views.py`](views~2epy.md) · exact · import · [`boats/urls.py:4`](../../../../../boats/urls.py#L4)

## Used by

- [folder `ferry`](../ferry.md) · exact · 1 relation of a part inside · [`ferry/urls.py:8`](../../../../../ferry/urls.py#L8)

## Addresses to check

- `/boats/<slug:name>/`

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__boats__urls_T2epy["Django URLs urls.py"]:::this
  python_app___Aroot__boats__views_T2epy["Django views views.py"]
  python_app___Aroot__ferry["folder ferry"]:::outside
  python_app___Aroot__boats__urls_T2epy --> python_app___Aroot__boats__views_T2epy
  python_app___Aroot__ferry --> python_app___Aroot__boats__urls_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
