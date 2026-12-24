---
type: Part
title: "Laravel mails app/Mail"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Laravel app `bakery`](../../@root.md) › [folder `app`](../app.md) › Laravel mails `app/Mail`

# Laravel mails `app/Mail`

- Kind: Laravel mails
- Code: [`app/Mail/OrderPaid.php`](../../../../../app/Mail/OrderPaid.php)

## What it does

No description yet.

## Entry points and pages

- Page `mail/paid-text.blade.php` · [PHP file `app/Mail/OrderPaid.php`](+m+ail/+o+rder+p+aid~2ephp.md) · [`resources/views/mail/paid-text.blade.php`](../../../../../resources/views/mail/paid-text.blade.php)
- Page `mail/paid.blade.php` · [PHP file `app/Mail/OrderPaid.php`](+m+ail/+o+rder+p+aid~2ephp.md) · [`resources/views/mail/paid.blade.php`](../../../../../resources/views/mail/paid.blade.php)

## Uses

- [folder `resources`](../resources.md) · exact · 1 relation of a part inside · [`app/Mail/OrderPaid.php:20`](../../../../../app/Mail/OrderPaid.php#L20)
- [Eloquent models `app/Models`](+m+odels.md) · exact · 1 relation of a part inside · [`app/Mail/OrderPaid.php:5`](../../../../../app/Mail/OrderPaid.php#L5)

Indirect: 2 more parts, through the parts above.

## Used by

- [folder `app/Http`](+h+ttp.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/PayController.php:5`](../../../../../app/Http/Controllers/PayController.php#L5)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__resources["folder resources"]:::outside
  php_app___Aroot__app___Ph_Pttp["folder Http"]
  php_app___Aroot__app___Pm_Pail["Laravel mails Mail"]:::this
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pm_Pail
  php_app___Aroot__app___Pm_Pail --> php_app___Aroot__resources
  php_app___Aroot__app___Pm_Pail --> php_app___Aroot__app___Pm_Podels
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 3 related parts outside and 3 relations.

```mermaid
flowchart TB
  php_app___Aroot__resources["folder resources"]:::outside
  php_app___Aroot__app___Ph_Pttp["folder Http"]:::outside
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  subgraph php_app___Aroot__app___Pm_Pail ["Laravel mails Mail"]
    php_app___Aroot__app___Pm_Pail___Po_Prder_Pp_Paid_T2ephp["PHP file OrderPaid.php"]
  end
  php_app___Aroot__app___Pm_Pail___Po_Prder_Pp_Paid_T2ephp --> php_app___Aroot__resources
  php_app___Aroot__app___Pm_Pail___Po_Prder_Pp_Paid_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pm_Pail___Po_Prder_Pp_Paid_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `app/Mail/OrderPaid.php`](+m+ail/+o+rder+p+aid~2ephp.md) · The receipt that a customer gets after the payment. · uses 2, used by 1
