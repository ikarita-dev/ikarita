---
type: Part
title: "PHP file app/Mail/OrderPaid.php"
description: "The receipt that a customer gets after the payment."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Laravel app `bakery`](../../../@root.md) › [folder `app`](../../app.md) › [Laravel mails `app/Mail`](../+m+ail.md) › PHP file `app/Mail/OrderPaid.php`

# PHP file `app/Mail/OrderPaid.php`

- Kind: PHP file
- Code: [`app/Mail/OrderPaid.php`](../../../../../../app/Mail/OrderPaid.php)

## What it does

> The receipt that a customer gets after the payment.

## Entry points and pages

- Page `mail/paid-text.blade.php` · [`resources/views/mail/paid-text.blade.php`](../../../../../../resources/views/mail/paid-text.blade.php)
- Page `mail/paid.blade.php` · [`resources/views/mail/paid.blade.php`](../../../../../../resources/views/mail/paid.blade.php)

## Uses

- [folder `resources`](../../resources.md) · exact · 1 relation of a part inside · [`app/Mail/OrderPaid.php:20`](../../../../../../app/Mail/OrderPaid.php#L20)
- [Eloquent models `app/Models`](../+m+odels.md) · exact · 1 relation of a part inside · [`app/Mail/OrderPaid.php:5`](../../../../../../app/Mail/OrderPaid.php#L5)

## Used by

- [folder `app/Http`](../+h+ttp.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/PayController.php:5`](../../../../../../app/Http/Controllers/PayController.php#L5)

## Addresses to check

- `/pay/{order}/{step?}`

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__resources["folder resources"]:::outside
  php_app___Aroot__app___Pm_Pail___Po_Prder_Pp_Paid_T2ephp["PHP file OrderPaid.php"]:::this
  php_app___Aroot__app___Ph_Pttp["folder Http"]:::outside
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__app___Pm_Pail___Po_Prder_Pp_Paid_T2ephp --> php_app___Aroot__resources
  php_app___Aroot__app___Pm_Pail___Po_Prder_Pp_Paid_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pm_Pail___Po_Prder_Pp_Paid_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
