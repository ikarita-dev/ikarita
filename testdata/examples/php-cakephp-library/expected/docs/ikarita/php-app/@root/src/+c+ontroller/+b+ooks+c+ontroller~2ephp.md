---
type: Part
title: "PHP file src/Controller/BooksController.php"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [CakePHP app `.`](../../../@root.md) › [folder `src`](../../src.md) › [CakePHP controllers `src/Controller`](../+c+ontroller.md) › PHP file `src/Controller/BooksController.php`

# PHP file `src/Controller/BooksController.php`

- Kind: PHP file
- Code: [`src/Controller/BooksController.php`](../../../../../../src/Controller/BooksController.php)
- Base class: `AppController`

## What it does

No description yet.

## Entry points and pages

- REST `ANY /Books` · [`src/Controller/BooksController.php:12`](../../../../../../src/Controller/BooksController.php#L12)
- Page `Books/index.php` · [`templates/Books/index.php`](../../../../../../templates/Books/index.php)

## Uses

- [folder `src/Model`](../+m+odel.md) · approximate · 2 relations of parts inside · [`src/Controller/BooksController.php:14`](../../../../../../src/Controller/BooksController.php#L14)
- [templates `templates`](../../templates.md) · exact · 1 relation of a part inside · [`src/Controller/BooksController.php:12`](../../../../../../src/Controller/BooksController.php#L12)

## Used by

- [settings `config`](../../config.md) · exact · 1 relation of a part inside · [`config/routes.php:7`](../../../../../../config/routes.php#L7)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  php_app___Aroot__src___Pc_Pontroller___Pb_Pooks_Pc_Pontroller_T2ephp["PHP file BooksController.php"]:::this
  php_app___Aroot__src___Pm_Podel["folder Model"]:::outside
  php_app___Aroot__templates["templates templates"]:::outside
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pb_Pooks_Pc_Pontroller_T2ephp
  php_app___Aroot__src___Pc_Pontroller___Pb_Pooks_Pc_Pontroller_T2ephp -.-> php_app___Aroot__src___Pm_Podel
  php_app___Aroot__src___Pc_Pontroller___Pb_Pooks_Pc_Pontroller_T2ephp --> php_app___Aroot__templates
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
