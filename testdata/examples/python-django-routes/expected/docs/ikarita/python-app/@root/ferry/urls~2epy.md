---
type: Part
title: "Django URLs ferry/urls.py"
description: "Gives each part of the site its address."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Django project `ferry`](../../@root.md) › [folder `ferry`](../ferry.md) › Django URLs `ferry/urls.py`

# Django URLs `ferry/urls.py`

- Kind: Django URLs
- Code: [`ferry/urls.py`](../../../../../ferry/urls.py)

## What it does

> Gives each part of the site its address.

## Entry points and pages

- REST `ANY /accounts/*` · [`ferry/urls.py:15`](../../../../../ferry/urls.py#L15)
- REST `ANY /admin/*` · [`ferry/urls.py:14`](../../../../../ferry/urls.py#L14)
- REST `GET /about/` · [`ferry/urls.py:18`](../../../../../ferry/urls.py#L18)
- Page `about.html` · [`templates/about.html`](../../../../../templates/about.html)

## Uses

- [Django app `boats`](../boats.md) · exact · 2 relations of parts inside · [`ferry/urls.py:9`](../../../../../ferry/urls.py#L9)
- [Django app `tickets`](../tickets.md) · exact · 2 relations of parts inside · [`ferry/urls.py:25`](../../../../../ferry/urls.py#L25)

## Used by

- [Django settings `ferry/settings.py`](settings~2epy.md) · approximate · `ROOT_URLCONF ferry.urls` · [`ferry/settings.py:7`](../../../../../ferry/settings.py#L7)

## Addresses to check

- More than 16 routes

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__ferry__settings_T2epy["Django settings settings.py"]
  python_app___Aroot__ferry__urls_T2epy["Django URLs urls.py"]:::this
  python_app___Aroot__boats["Django app boats"]:::outside
  python_app___Aroot__tickets["Django app tickets"]:::outside
  python_app___Aroot__ferry__settings_T2epy -.-> python_app___Aroot__ferry__urls_T2epy
  python_app___Aroot__ferry__urls_T2epy --> python_app___Aroot__boats
  python_app___Aroot__ferry__urls_T2epy --> python_app___Aroot__tickets
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
