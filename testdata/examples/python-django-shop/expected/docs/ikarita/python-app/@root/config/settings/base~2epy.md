---
type: Part
title: "Python file config/settings/base.py"
description: "The settings that each environment shares."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Django project `shop`](../../../@root.md) › [folder `config`](../../config.md) › [Django settings `config/settings`](../settings.md) › Python file `config/settings/base.py`

# Python file `config/settings/base.py`

- Kind: Python file
- Code: [`config/settings/base.py`](../../../../../../config/settings/base.py)

## What it does

> The settings that each environment shares.

## Entry points and pages

None.

## Uses

- [Django middleware `config/middleware.py`](../middleware~2epy.md) · approximate · `MIDDLEWARE config.middleware.SellerMiddleware` · [`config/settings/base.py:19`](../../../../../../config/settings/base.py#L19)
- [Django URLs `config/urls.py`](../urls~2epy.md) · approximate · `ROOT_URLCONF config.urls` · [`config/settings/base.py:22`](../../../../../../config/settings/base.py#L22)

## Used by

- [Python file `config/settings/dev.py`](dev~2epy.md) · exact · import · [`config/settings/dev.py:1`](../../../../../../config/settings/dev.py#L1)

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__config__middleware_T2epy["Django middleware middleware.py"]:::outside
  python_app___Aroot__config__settings__base_T2epy["Python file base.py"]:::this
  python_app___Aroot__config__settings__dev_T2epy["Python file dev.py"]
  python_app___Aroot__config__urls_T2epy["Django URLs urls.py"]:::outside
  python_app___Aroot__config__settings__base_T2epy -.-> python_app___Aroot__config__middleware_T2epy
  python_app___Aroot__config__settings__base_T2epy -.-> python_app___Aroot__config__urls_T2epy
  python_app___Aroot__config__settings__dev_T2epy --> python_app___Aroot__config__settings__base_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
