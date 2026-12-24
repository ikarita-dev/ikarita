---
type: Part
title: "templates templates/layout"
description: "Templates: files `1 .php`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [CakePHP app `reading-room`](../../@root.md) › [templates `templates`](../templates.md) › templates `templates/layout`

# templates `templates/layout`

- Kind: templates
- Code: [`templates/layout/`](../../../../../templates/layout/)

## What it does

- Files: `1 .php`

## Entry points and pages

None.

## Uses

- [static folder `webroot`](../webroot.md) · exact · loads `css/main.css` · [`templates/layout/default.php:1`](../../../../../templates/layout/default.php#L1)

## Used by

- [templates `templates/Books`](+b+ooks.md) · exact · includes `layout/default.php` · [`templates/Books/index.php`](../../../../../templates/Books/index.php)
- [templates `templates/Members`](+m+embers.md) · exact · includes `layout/default.php` · [`templates/Members/index.php`](../../../../../templates/Members/index.php)
- [templates `templates/Notes`](+n+otes.md) · exact · includes `layout/default.php` · [`templates/Notes/index.php`](../../../../../templates/Notes/index.php)

Indirect: 1 more part, through the parts above.

## Addresses to check

- `default.php`: `/`, `/books`, `/books/{id}`, `/books/{id}/lend`, `/members`, `/members/{id}`, `/notes`

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__webroot["static folder webroot"]:::outside
  php_app___Aroot__templates___Pb_Pooks["templates Books"]
  php_app___Aroot__templates___Pm_Pembers["templates Members"]
  php_app___Aroot__templates___Pn_Potes["templates Notes"]
  php_app___Aroot__templates__layout["templates layout"]:::this
  php_app___Aroot__templates___Pb_Pooks --> php_app___Aroot__templates__layout
  php_app___Aroot__templates___Pm_Pembers --> php_app___Aroot__templates__layout
  php_app___Aroot__templates___Pn_Potes --> php_app___Aroot__templates__layout
  php_app___Aroot__templates__layout --> php_app___Aroot__webroot
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
