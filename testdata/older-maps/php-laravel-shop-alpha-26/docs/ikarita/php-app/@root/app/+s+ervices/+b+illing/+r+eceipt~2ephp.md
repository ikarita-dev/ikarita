---
type: Part
title: "PHP file app/Services/Billing/Receipt.php"
description: "Text of this part for the test."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Laravel app `shop`](../../../../@root.md) › [folder `app`](../../../app.md) › [folder `app/Services`](../../+s+ervices.md) › [folder `app/Services/Billing`](../+b+illing.md) › PHP file `app/Services/Billing/Receipt.php`

# PHP file `app/Services/Billing/Receipt.php`

- Kind: PHP file
- Code: [`app/Services/Billing/Receipt.php`](../../../../../../../app/Services/Billing/Receipt.php)

## What it does

> Text of this part for the test.

Written by t/m on 2026-12-24, for commit 84036fe.

## Entry points and pages

None.

## Uses

- [PHP file `app/helpers.php`](../../helpers~2ephp.md) · approximate · `function format_price` · [`app/Services/Billing/Receipt.php:16`](../../../../../../../app/Services/Billing/Receipt.php#L16)
- [Eloquent models `app/Models`](../../+m+odels.md) · exact · 1 relation of a part inside · [`app/Services/Billing/Receipt.php:5`](../../../../../../../app/Services/Billing/Receipt.php#L5)

## Used by

- [PHP file `app/Services/Billing/RefundOrder.php`](+r+efund+o+rder~2ephp.md) · exact · class `App\Services\Billing\Receipt` · [`app/Services/Billing/RefundOrder.php:17`](../../../../../../../app/Services/Billing/RefundOrder.php#L17)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Ps_Pervices___Pb_Pilling___Pr_Peceipt_T2ephp["PHP file Receipt.php"]:::this
  php_app___Aroot__app___Ps_Pervices___Pb_Pilling___Pr_Pefund_Po_Prder_T2ephp["PHP file RefundOrder.php"]
  php_app___Aroot__app__helpers_T2ephp["PHP file helpers.php"]:::outside
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__app___Ps_Pervices___Pb_Pilling___Pr_Peceipt_T2ephp -.-> php_app___Aroot__app__helpers_T2ephp
  php_app___Aroot__app___Ps_Pervices___Pb_Pilling___Pr_Peceipt_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ps_Pervices___Pb_Pilling___Pr_Pefund_Po_Prder_T2ephp --> php_app___Aroot__app___Ps_Pervices___Pb_Pilling___Pr_Peceipt_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
