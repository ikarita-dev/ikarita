---
type: Part
title: "Django settings config/settings"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Django project `shop`](../../@root.md) › [folder `config`](../config.md) › Django settings `config/settings`

# Django settings `config/settings`

- Kind: Django settings
- Code: [`config/settings/__init__.py`](../../../../../config/settings/__init__.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [Django middleware `config/middleware.py`](middleware~2epy.md) · approximate · 1 relation of a part inside · [`config/settings/base.py:19`](../../../../../config/settings/base.py#L19)
- [Django URLs `config/urls.py`](urls~2epy.md) · approximate · 1 relation of a part inside · [`config/settings/base.py:22`](../../../../../config/settings/base.py#L22)

Indirect: 2 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__config__middleware_T2epy["Django middleware middleware.py"]
  python_app___Aroot__config__urls_T2epy["Django URLs urls.py"]
  python_app___Aroot__config__settings["Django settings settings"]:::this
  python_app___Aroot__config__settings -.-> python_app___Aroot__config__middleware_T2epy
  python_app___Aroot__config__settings -.-> python_app___Aroot__config__urls_T2epy
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 2 related parts outside and 3 relations.

```mermaid
flowchart TB
  python_app___Aroot__config__middleware_T2epy["Django middleware middleware.py"]:::outside
  python_app___Aroot__config__urls_T2epy["Django URLs urls.py"]:::outside
  subgraph python_app___Aroot__config__settings ["Django settings settings"]
    python_app___Aroot__config__settings__base_T2epy["Python file base.py"]
    python_app___Aroot__config__settings__dev_T2epy["Python file dev.py"]
  end
  python_app___Aroot__config__settings__base_T2epy -.-> python_app___Aroot__config__middleware_T2epy
  python_app___Aroot__config__settings__base_T2epy -.-> python_app___Aroot__config__urls_T2epy
  python_app___Aroot__config__settings__dev_T2epy --> python_app___Aroot__config__settings__base_T2epy
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `config/settings/dev.py`](settings/dev~2epy.md) · No description yet. · uses 1, used by 0

### Row 2

- [Python file `config/settings/base.py`](settings/base~2epy.md) · The settings that each environment shares. · uses 2, used by 1
