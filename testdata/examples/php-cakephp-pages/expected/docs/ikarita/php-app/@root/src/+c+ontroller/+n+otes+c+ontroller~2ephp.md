---
type: Part
title: "PHP file src/Controller/NotesController.php"
description: "Shows the notes of the team."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [CakePHP app `reading-room`](../../../@root.md) › [folder `src`](../../src.md) › [CakePHP controllers `src/Controller`](../+c+ontroller.md) › PHP file `src/Controller/NotesController.php`

# PHP file `src/Controller/NotesController.php`

- Kind: PHP file
- Code: [`src/Controller/NotesController.php`](../../../../../../src/Controller/NotesController.php)
- Base class: `AppController`

## What it does

> Shows the notes of the team. It uses no table.

## Entry points and pages

- REST `ANY /notes` · [`src/Controller/NotesController.php:10`](../../../../../../src/Controller/NotesController.php#L10)
- Page `Notes/index.php` · [`templates/Notes/index.php`](../../../../../../templates/Notes/index.php)

## Uses

- [templates `templates`](../../templates.md) · exact · 1 relation of a part inside · [`src/Controller/NotesController.php:10`](../../../../../../src/Controller/NotesController.php#L10)

## Used by

- [settings `config`](../../config.md) · exact · 1 relation of a part inside · [`config/routes.php:14`](../../../../../../config/routes.php#L14)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  php_app___Aroot__src___Pc_Pontroller___Pn_Potes_Pc_Pontroller_T2ephp["PHP file NotesController.php"]:::this
  php_app___Aroot__templates["templates templates"]:::outside
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pn_Potes_Pc_Pontroller_T2ephp
  php_app___Aroot__src___Pc_Pontroller___Pn_Potes_Pc_Pontroller_T2ephp --> php_app___Aroot__templates
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
