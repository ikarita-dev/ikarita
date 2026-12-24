---
type: Part
title: "PHP file app/Http/Controllers/PayController.php"
description: "Takes the payment of one order and sends its receipt."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Laravel app `bakery`](../../../../@root.md) › [folder `app`](../../../app.md) › [folder `app/Http`](../../+h+ttp.md) › [Laravel controllers `app/Http/Controllers`](../+c+ontrollers.md) › PHP file `app/Http/Controllers/PayController.php`

# PHP file `app/Http/Controllers/PayController.php`

- Kind: PHP file
- Code: [`app/Http/Controllers/PayController.php`](../../../../../../../app/Http/Controllers/PayController.php)
- Base class: `Controller`

## What it does

> Takes the payment of one order and sends its receipt.

## Entry points and pages

- REST `ANY /debug` · [`app/Http/Controllers/PayController.php:18`](../../../../../../../app/Http/Controllers/PayController.php#L18)
- REST `GET /pay/{order}/{step?}` · [`app/Http/Controllers/PayController.php:13`](../../../../../../../app/Http/Controllers/PayController.php#L13)
- REST `POST /pay/{order}/{step?}` · [`app/Http/Controllers/PayController.php:13`](../../../../../../../app/Http/Controllers/PayController.php#L13)

## Uses

- [Laravel mails `app/Mail`](../../+m+ail.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/PayController.php:5`](../../../../../../../app/Http/Controllers/PayController.php#L5)
- [Eloquent models `app/Models`](../../+m+odels.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/PayController.php:6`](../../../../../../../app/Http/Controllers/PayController.php#L6)

## Used by

- [folder `resources`](../../../resources.md) · approximate · 1 relation of a part inside · [`resources/js/cakes.js:11`](../../../../../../../resources/js/cakes.js#L11)
- [routes `routes`](../../../routes.md) · exact · runs `GET /pay/{order}/{step?}` · [`routes/web.php:20`](../../../../../../../routes/web.php#L20)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__resources["folder resources"]:::outside
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pp_Pay_Pc_Pontroller_T2ephp["PHP file PayController.php"]:::this
  php_app___Aroot__app___Pm_Pail["Laravel mails Mail"]:::outside
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__routes["routes routes"]:::outside
  php_app___Aroot__resources -.-> php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pp_Pay_Pc_Pontroller_T2ephp
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pp_Pay_Pc_Pontroller_T2ephp --> php_app___Aroot__app___Pm_Pail
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pp_Pay_Pc_Pontroller_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pp_Pay_Pc_Pontroller_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
