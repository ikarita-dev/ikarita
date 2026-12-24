---
type: Part
title: "PHP file src/Controller/MembersController.php"
description: "Shows the members of the reading room."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [CakePHP app `reading-room`](../../../@root.md) › [folder `src`](../../src.md) › [CakePHP controllers `src/Controller`](../+c+ontroller.md) › PHP file `src/Controller/MembersController.php`

# PHP file `src/Controller/MembersController.php`

- Kind: PHP file
- Code: [`src/Controller/MembersController.php`](../../../../../../src/Controller/MembersController.php)
- Base class: `AppController`

## What it does

> Shows the members of the reading room.

## Entry points and pages

- REST `ANY /members` · [`src/Controller/MembersController.php:10`](../../../../../../src/Controller/MembersController.php#L10)
- REST `ANY /members/{id}` · [`src/Controller/MembersController.php:15`](../../../../../../src/Controller/MembersController.php#L15)
- Page `Members/index.php` · [`templates/Members/index.php`](../../../../../../templates/Members/index.php)
- Page `Members/view.php` · [`templates/Members/view.php`](../../../../../../templates/Members/view.php)

## Uses

- [folder `src/Model`](../+m+odel.md) · approximate · 2 relations of parts inside · [`src/Controller/MembersController.php:18`](../../../../../../src/Controller/MembersController.php#L18)
- [templates `templates`](../../templates.md) · exact · 1 relation of a part inside · [`src/Controller/MembersController.php:10`](../../../../../../src/Controller/MembersController.php#L10)

## Used by

- [settings `config`](../../config.md) · exact · 1 relation of a part inside · [`config/routes.php:12`](../../../../../../config/routes.php#L12)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  php_app___Aroot__src___Pc_Pontroller___Pm_Pembers_Pc_Pontroller_T2ephp["PHP file MembersController.php"]:::this
  php_app___Aroot__src___Pm_Podel["folder Model"]:::outside
  php_app___Aroot__templates["templates templates"]:::outside
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pm_Pembers_Pc_Pontroller_T2ephp
  php_app___Aroot__src___Pc_Pontroller___Pm_Pembers_Pc_Pontroller_T2ephp -.-> php_app___Aroot__src___Pm_Podel
  php_app___Aroot__src___Pc_Pontroller___Pm_Pembers_Pc_Pontroller_T2ephp --> php_app___Aroot__templates
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
