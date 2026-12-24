---
type: Part
title: "Flask blueprint library/pages.py"
description: "Shows the first pages of the site."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Flask app `library`](../../@root.md) › [folder `library`](../library.md) › Flask blueprint `library/pages.py`

# Flask blueprint `library/pages.py`

- Kind: Flask blueprint
- Code: [`library/pages.py`](../../../../../library/pages.py)

## What it does

> Shows the first pages of the site.

## Entry points and pages

- REST `GET /` · [`library/pages.py:9`](../../../../../library/pages.py#L9)
- REST `GET /contact` · [`library/pages.py:14`](../../../../../library/pages.py#L14)
- REST `GET /index` · [`library/pages.py:9`](../../../../../library/pages.py#L9)
- REST `POST /contact` · [`library/pages.py:14`](../../../../../library/pages.py#L14)
- Page `contact.html` · [`library/templates/contact.html`](../../../../../library/templates/contact.html)
- Page `index.html` · [`library/templates/index.html`](../../../../../library/templates/index.html)

## Uses

None.

## Used by

- [Python file `library/__init__.py`](__init__~2epy.md) · exact · import · [`library/__init__.py:11`](../../../../../library/__init__.py#L11)

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__library___U_Uinit_U_U_T2epy["Python file __init__.py"]
  python_app___Aroot__library__pages_T2epy["Flask blueprint pages.py"]:::this
  python_app___Aroot__library___U_Uinit_U_U_T2epy --> python_app___Aroot__library__pages_T2epy
  classDef this stroke-width:3px
```
