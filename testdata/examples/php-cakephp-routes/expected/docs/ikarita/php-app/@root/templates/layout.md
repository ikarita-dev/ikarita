---
type: Part
title: "templates templates/layout"
description: "Templates: files `1 .php`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [CakePHP app `garden`](../../@root.md) › [templates `templates`](../templates.md) › templates `templates/layout`

# templates `templates/layout`

- Kind: templates
- Code: [`templates/layout/`](../../../../../templates/layout/)

## What it does

- Files: `1 .php`

## Entry points and pages

None.

## Uses

None.

## Used by

- [CakePHP plugins `plugins`](../plugins.md) · exact · 1 relation of a part inside · [`plugins/Seeds/templates/Packets/index.php`](../../../../../plugins/Seeds/templates/Packets/index.php)
- [templates `templates/Admin`](+a+dmin.md) · exact · 1 relation of a part inside · [`templates/Admin/Dashboard/index.php`](../../../../../templates/Admin/Dashboard/index.php)
- [templates `templates/GardenBeds`](+g+arden+b+eds.md) · exact · includes `layout/default.php` · [`templates/GardenBeds/edit.php`](../../../../../templates/GardenBeds/edit.php)

Indirect: 1 more part, through the parts above.

## Addresses to check

- `default.php`: `/admin`, `/admin/log/{id}`, `/garden-beds`, `/garden-beds/edit/*`, `/garden-beds/view-all/*`, `/seeds/packets`

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__plugins["CakePHP plugins plugins"]:::outside
  php_app___Aroot__templates___Pa_Pdmin["templates Admin"]
  php_app___Aroot__templates___Pg_Parden_Pb_Peds["templates GardenBeds"]
  php_app___Aroot__templates__layout["templates layout"]:::this
  php_app___Aroot__plugins --> php_app___Aroot__templates__layout
  php_app___Aroot__templates___Pa_Pdmin --> php_app___Aroot__templates__layout
  php_app___Aroot__templates___Pg_Parden_Pb_Peds --> php_app___Aroot__templates__layout
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
