---
type: Part
title: "Django app docs"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Django project `shop`](../@root.md) › Django app `docs`

# Django app `docs`

- Kind: Django app
- Code: [`docs/__init__.py`](../../../../docs/__init__.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

- [folder `config`](config.md) · approximate · 1 relation of a part inside · [`config/urls.py:7`](../../../../config/urls.py#L7)

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__config["folder config"]
  python_app___Aroot__docs["Django app docs"]:::this
  python_app___Aroot__config -.-> python_app___Aroot__docs
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  python_app___Aroot__config["folder config"]:::outside
  subgraph python_app___Aroot__docs ["Django app docs"]
    python_app___Aroot__docs__urls_T2epy["Django URLs urls.py"]
    python_app___Aroot__docs__views_T2epy["Django views views.py"]
  end
  python_app___Aroot__docs__urls_T2epy --> python_app___Aroot__docs__views_T2epy
  python_app___Aroot__config -.-> python_app___Aroot__docs__urls_T2epy
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Django URLs `docs/urls.py`](docs/urls~2epy.md) · No description yet. · uses 1, used by 1

### Row 2

- [Django views `docs/views.py`](docs/views~2epy.md) · Shows the help pages. · uses 0, used by 1
