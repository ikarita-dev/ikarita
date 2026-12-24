---
type: Part
title: "templates templates/layout"
description: "Templates: files `1 .php`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [CakePHP app `bike-workshop`](../../@root.md) › [templates `templates`](../templates.md) › templates `templates/layout`

# templates `templates/layout`

- Kind: templates
- Code: [`templates/layout/`](../../../../../templates/layout/)

## What it does

- Files: `1 .php`

## Entry points and pages

None.

## Uses

- [static folder `webroot`](../webroot.md) · exact · loads `css/main.css` · [`templates/layout/default.php:2`](../../../../../templates/layout/default.php#L2)

## Used by

- [templates `templates/Bikes`](+b+ikes.md) · exact · includes `layout/default.php` · [`templates/Bikes/search.php`](../../../../../templates/Bikes/search.php)
- [templates `templates/Desk`](+d+esk.md) · exact · includes `layout/default.php` · [`templates/Desk/help.php`](../../../../../templates/Desk/help.php)
- [templates `templates/Repairs`](+r+epairs.md) · exact · includes `layout/default.php` · [`templates/Repairs/index.php`](../../../../../templates/Repairs/index.php)

Indirect: 1 more part, through the parts above.

## Addresses to check

- `default.php`: `/`, `/bikes`, `/bikes/{id}`, `/help`, `/repairs`, `/repairs/{id}`, `/repairs/{id}/close`

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__webroot["static folder webroot"]:::outside
  php_app___Aroot__templates___Pb_Pikes["templates Bikes"]
  php_app___Aroot__templates___Pd_Pesk["templates Desk"]
  php_app___Aroot__templates___Pr_Pepairs["templates Repairs"]
  php_app___Aroot__templates__layout["templates layout"]:::this
  php_app___Aroot__templates___Pb_Pikes --> php_app___Aroot__templates__layout
  php_app___Aroot__templates___Pd_Pesk --> php_app___Aroot__templates__layout
  php_app___Aroot__templates___Pr_Pepairs --> php_app___Aroot__templates__layout
  php_app___Aroot__templates__layout --> php_app___Aroot__webroot
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
