---
type: Part
title: "folder ferry"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Django project `ferry`](../@root.md) › folder `ferry`

# folder `ferry`

- Kind: folder
- Code: [`ferry/__init__.py`](../../../../ferry/__init__.py)

## What it does

No description yet.

## Entry points and pages

- REST `ANY /accounts/*` · [Django URLs `ferry/urls.py`](ferry/urls~2epy.md) · [`ferry/urls.py:15`](../../../../ferry/urls.py#L15)
- REST `ANY /admin/*` · [Django URLs `ferry/urls.py`](ferry/urls~2epy.md) · [`ferry/urls.py:14`](../../../../ferry/urls.py#L14)
- REST `GET /about/` · [Django URLs `ferry/urls.py`](ferry/urls~2epy.md) · [`ferry/urls.py:18`](../../../../ferry/urls.py#L18)
- Page `about.html` · [Django URLs `ferry/urls.py`](ferry/urls~2epy.md) · [`templates/about.html`](../../../../templates/about.html)

## Uses

- [Django app `boats`](boats.md) · exact · 2 relations of parts inside · [`ferry/urls.py:9`](../../../../ferry/urls.py#L9)
- [Django app `tickets`](tickets.md) · exact · 2 relations of parts inside · [`ferry/urls.py:25`](../../../../ferry/urls.py#L25)

## Used by

None.

## Addresses to check

- `urls.py`: More than 16 routes

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__boats["Django app boats"]
  python_app___Aroot__ferry["folder ferry"]:::this
  python_app___Aroot__tickets["Django app tickets"]
  python_app___Aroot__ferry --> python_app___Aroot__boats
  python_app___Aroot__ferry --> python_app___Aroot__tickets
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 2 related parts outside and 3 relations.

```mermaid
flowchart TB
  python_app___Aroot__boats["Django app boats"]:::outside
  python_app___Aroot__tickets["Django app tickets"]:::outside
  subgraph python_app___Aroot__ferry ["folder ferry"]
    python_app___Aroot__ferry__settings_T2epy["Django settings settings.py"]
    python_app___Aroot__ferry__urls_T2epy["Django URLs urls.py"]
  end
  python_app___Aroot__ferry__settings_T2epy -.-> python_app___Aroot__ferry__urls_T2epy
  python_app___Aroot__ferry__urls_T2epy --> python_app___Aroot__boats
  python_app___Aroot__ferry__urls_T2epy --> python_app___Aroot__tickets
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Django settings `ferry/settings.py`](ferry/settings~2epy.md) · The settings of the site. · uses 1, used by 0

### Row 2

- [Django URLs `ferry/urls.py`](ferry/urls~2epy.md) · Gives each part of the site its address. · uses 2, used by 1
