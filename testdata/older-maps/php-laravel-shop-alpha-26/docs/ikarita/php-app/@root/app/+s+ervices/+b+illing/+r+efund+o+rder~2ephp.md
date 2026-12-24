---
type: Part
title: "PHP file app/Services/Billing/RefundOrder.php"
description: "Text of this part for the test."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Laravel app `shop`](../../../../@root.md) › [folder `app`](../../../app.md) › [folder `app/Services`](../../+s+ervices.md) › [folder `app/Services/Billing`](../+b+illing.md) › PHP file `app/Services/Billing/RefundOrder.php`

# PHP file `app/Services/Billing/RefundOrder.php`

- Kind: PHP file
- Code: [`app/Services/Billing/RefundOrder.php`](../../../../../../../app/Services/Billing/RefundOrder.php)

## What it does

The description file:

> Text of this part for the test.

Written by t/m on 2026-12-24, for commit 84036fe.

The doc comment:

> Gives the money of an order back and writes the receipt.

## Entry points and pages

None.

## Uses

- [PHP file `app/Services/Billing/Receipt.php`](+r+eceipt~2ephp.md) · exact · class `App\Services\Billing\Receipt` · [`app/Services/Billing/RefundOrder.php:17`](../../../../../../../app/Services/Billing/RefundOrder.php#L17)
- [folder `app/Contracts`](../../+c+ontracts.md) · exact · 1 relation of a part inside · [`app/Services/Billing/RefundOrder.php:5`](../../../../../../../app/Services/Billing/RefundOrder.php#L5)
- [Eloquent models `app/Models`](../../+m+odels.md) · exact · 1 relation of a part inside · [`app/Services/Billing/RefundOrder.php:6`](../../../../../../../app/Services/Billing/RefundOrder.php#L6)

Indirect: 1 more part, through the parts above.

## Used by

- [folder `app/Http`](../../+h+ttp.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/OrderController.php:7`](../../../../../../../app/Http/Controllers/OrderController.php#L7)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Ps_Pervices___Pb_Pilling___Pr_Peceipt_T2ephp["PHP file Receipt.php"]
  php_app___Aroot__app___Ps_Pervices___Pb_Pilling___Pr_Pefund_Po_Prder_T2ephp["PHP file RefundOrder.php"]:::this
  php_app___Aroot__app___Pc_Pontracts["folder Contracts"]:::outside
  php_app___Aroot__app___Ph_Pttp["folder Http"]:::outside
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__app___Ps_Pervices___Pb_Pilling___Pr_Pefund_Po_Prder_T2ephp --> php_app___Aroot__app___Ps_Pervices___Pb_Pilling___Pr_Peceipt_T2ephp
  php_app___Aroot__app___Ps_Pervices___Pb_Pilling___Pr_Pefund_Po_Prder_T2ephp --> php_app___Aroot__app___Pc_Pontracts
  php_app___Aroot__app___Ps_Pervices___Pb_Pilling___Pr_Pefund_Po_Prder_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Ps_Pervices___Pb_Pilling___Pr_Pefund_Po_Prder_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
