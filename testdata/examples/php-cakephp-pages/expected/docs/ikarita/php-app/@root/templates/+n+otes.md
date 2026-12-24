---
type: Part
title: "templates templates/Notes"
description: "Templates: files `1 .php`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [CakePHP app `reading-room`](../../@root.md) › [templates `templates`](../templates.md) › templates `templates/Notes`

# templates `templates/Notes`

- Kind: templates
- Code: [`templates/Notes/`](../../../../../templates/Notes/)

## What it does

- Files: `1 .php`

## Entry points and pages

None.

## Uses

- [templates `templates/layout`](layout.md) · exact · includes `layout/default.php` · [`templates/Notes/index.php`](../../../../../templates/Notes/index.php)

Indirect: 1 more part, through the parts above.

## Used by

- [folder `src`](../src.md) · exact · 1 relation of a part inside · [`src/Controller/NotesController.php:10`](../../../../../src/Controller/NotesController.php#L10)

## Addresses to check

- `index.php`: `/notes`

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__src["folder src"]:::outside
  php_app___Aroot__templates___Pn_Potes["templates Notes"]:::this
  php_app___Aroot__templates__layout["templates layout"]
  php_app___Aroot__src --> php_app___Aroot__templates___Pn_Potes
  php_app___Aroot__templates___Pn_Potes --> php_app___Aroot__templates__layout
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
