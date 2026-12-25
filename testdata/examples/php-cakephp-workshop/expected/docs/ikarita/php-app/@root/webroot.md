---
type: Part
title: "static folder webroot"
description: "Static folder: files `1 .css`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [CakePHP app `bike-workshop`](../@root.md) › static folder `webroot`

# static folder `webroot`

- Kind: static folder
- Code: [`webroot/`](../../../../webroot/)

## What it does

- Files: `1 .css`
- Folders: `css`
- Served at: `/`

## Entry points and pages

None.

## Uses

None.

## Used by

- [templates `templates`](templates.md) · exact · 1 relation of a part inside · [`templates/layout/default.php:2`](../../../../templates/layout/default.php#L2)

Indirect: 2 more parts, through the parts above.

## Addresses to check

- `css/main.css`: `/`, `/bikes`, `/bikes/{id}`, `/help`, `/repairs`, `/repairs/{id}`, `/repairs/{id}/close`

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__webroot["static folder webroot"]:::this
  php_app___Aroot__templates["templates templates"]
  php_app___Aroot__templates --> php_app___Aroot__webroot
  classDef this stroke-width:3px
```
