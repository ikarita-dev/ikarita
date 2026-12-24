---
type: Part
title: "PHP file app/Events/OrderPaid.php"
description: "Text of this part for the test."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Laravel app `shop`](../../../@root.md) › [folder `app`](../../app.md) › [Laravel events `app/Events`](../+e+vents.md) › PHP file `app/Events/OrderPaid.php`

# PHP file `app/Events/OrderPaid.php`

- Kind: PHP file
- Code: [`app/Events/OrderPaid.php`](../../../../../../app/Events/OrderPaid.php)

## What it does

The description file:

> Text of this part for the test.

Written by t/m on 2026-12-24, for commit 84036fe.

The doc comment:

> Says that a customer paid an order.

## Entry points and pages

None.

## Uses

- [Eloquent models `app/Models`](../+m+odels.md) · exact · 1 relation of a part inside · [`app/Events/OrderPaid.php:5`](../../../../../../app/Events/OrderPaid.php#L5)

## Used by

- [folder `app/Http`](../+h+ttp.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/OrderController.php:5`](../../../../../../app/Http/Controllers/OrderController.php#L5)
- [event listeners `app/Listeners`](../+l+isteners.md) · exact · 1 relation of a part inside · [`app/Listeners/SendReceipt.php:5`](../../../../../../app/Listeners/SendReceipt.php#L5)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Pe_Pvents___Po_Prder_Pp_Paid_T2ephp["PHP file OrderPaid.php"]:::this
  php_app___Aroot__app___Ph_Pttp["folder Http"]:::outside
  php_app___Aroot__app___Pl_Pisteners["event listeners Listeners"]:::outside
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__app___Pe_Pvents___Po_Prder_Pp_Paid_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pe_Pvents___Po_Prder_Pp_Paid_T2ephp
  php_app___Aroot__app___Pl_Pisteners --> php_app___Aroot__app___Pe_Pvents___Po_Prder_Pp_Paid_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
