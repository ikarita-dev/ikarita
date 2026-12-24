---
type: Part
title: "PHP file src/Controller/BooksController.php"
description: "Shows the books and lends them."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [CakePHP app `reading-room`](../../../@root.md) › [folder `src`](../../src.md) › [CakePHP controllers `src/Controller`](../+c+ontroller.md) › PHP file `src/Controller/BooksController.php`

# PHP file `src/Controller/BooksController.php`

- Kind: PHP file
- Code: [`src/Controller/BooksController.php`](../../../../../../src/Controller/BooksController.php)
- Base class: `AppController`

## What it does

> Shows the books and lends them.

## Entry points and pages

- REST `ANY /` · [`src/Controller/BooksController.php:21`](../../../../../../src/Controller/BooksController.php#L21)
- REST `ANY /books` · [`src/Controller/BooksController.php:21`](../../../../../../src/Controller/BooksController.php#L21)
- REST `ANY /books/{id}` · [`src/Controller/BooksController.php:26`](../../../../../../src/Controller/BooksController.php#L26)
- REST `ANY /books/{id}/label` · [`src/Controller/BooksController.php:38`](../../../../../../src/Controller/BooksController.php#L38)
- REST `ANY /books/{id}/lend` · [`src/Controller/BooksController.php:32`](../../../../../../src/Controller/BooksController.php#L32)
- Page `Books/index.php` · [`templates/Books/index.php`](../../../../../../templates/Books/index.php)
- Page `Books/label.php` · [`templates/Books/label.php`](../../../../../../templates/Books/label.php)
- Page `Books/view.php` · [`templates/Books/view.php`](../../../../../../templates/Books/view.php)

## Uses

- [settings `config`](../../config.md) · approximate · uses `config/app.php` · [`src/Controller/BooksController.php:34`](../../../../../../src/Controller/BooksController.php#L34)
- [folder `src/Model`](../+m+odel.md) · approximate · 2 relations of parts inside · [`src/Controller/BooksController.php:23`](../../../../../../src/Controller/BooksController.php#L23)
- [folder `src/Service`](../+s+ervice.md) · exact · 1 relation of a part inside · [`src/Controller/BooksController.php:5`](../../../../../../src/Controller/BooksController.php#L5)
- [templates `templates`](../../templates.md) · exact · 1 relation of a part inside · [`src/Controller/BooksController.php:21`](../../../../../../src/Controller/BooksController.php#L21)

Indirect: 3 more parts, through the parts above.

## Used by

- [settings `config`](../../config.md) · exact · 1 relation of a part inside · [`config/routes.php:7`](../../../../../../config/routes.php#L7)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  php_app___Aroot__src___Pc_Pontroller___Pb_Pooks_Pc_Pontroller_T2ephp["PHP file BooksController.php"]:::this
  php_app___Aroot__src___Pm_Podel["folder Model"]:::outside
  php_app___Aroot__src___Ps_Pervice["folder Service"]:::outside
  php_app___Aroot__templates["templates templates"]:::outside
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pb_Pooks_Pc_Pontroller_T2ephp
  php_app___Aroot__src___Pc_Pontroller___Pb_Pooks_Pc_Pontroller_T2ephp -.-> php_app___Aroot__config
  php_app___Aroot__src___Pc_Pontroller___Pb_Pooks_Pc_Pontroller_T2ephp -.-> php_app___Aroot__src___Pm_Podel
  php_app___Aroot__src___Pc_Pontroller___Pb_Pooks_Pc_Pontroller_T2ephp --> php_app___Aroot__src___Ps_Pervice
  php_app___Aroot__src___Pc_Pontroller___Pb_Pooks_Pc_Pontroller_T2ephp --> php_app___Aroot__templates
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
