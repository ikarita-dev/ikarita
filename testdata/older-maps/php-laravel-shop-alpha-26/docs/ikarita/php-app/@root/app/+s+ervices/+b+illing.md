---
type: Part
title: "folder app/Services/Billing"
description: "Text of this part for the test."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Laravel app `shop`](../../../@root.md) › [folder `app`](../../app.md) › [folder `app/Services`](../+s+ervices.md) › folder `app/Services/Billing`

# folder `app/Services/Billing`

- Kind: folder
- Code: [`app/Services/Billing/Receipt.php`](../../../../../../app/Services/Billing/Receipt.php)

## What it does

> Text of this part for the test.

Written by t/m on 2026-12-24, for commit 84036fe.

## Entry points and pages

None.

## Uses

- [PHP file `app/helpers.php`](../helpers~2ephp.md) · approximate · 1 relation of a part inside · [`app/Services/Billing/Receipt.php:16`](../../../../../../app/Services/Billing/Receipt.php#L16)
- [folder `app/Contracts`](../+c+ontracts.md) · exact · 2 relations of parts inside · [`app/Services/Billing/RefundOrder.php:5`](../../../../../../app/Services/Billing/RefundOrder.php#L5)
- [Eloquent models `app/Models`](../+m+odels.md) · exact · 2 relations of parts inside · [`app/Services/Billing/Receipt.php:5`](../../../../../../app/Services/Billing/Receipt.php#L5)
- [payment service `Stripe`](../../../../outside-service/service-stripe.md) · exact · 1 relation of a part inside · [`app/Services/Billing/StripeGateway.php:6`](../../../../../../app/Services/Billing/StripeGateway.php#L6)

## Used by

- [folder `app/Http`](../+h+ttp.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/OrderController.php:7`](../../../../../../app/Http/Controllers/OrderController.php#L7)
- [service providers `app/Providers`](../+p+roviders.md) · exact · 1 relation of a part inside · [`app/Providers/AppServiceProvider.php:6`](../../../../../../app/Providers/AppServiceProvider.php#L6)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app__helpers_T2ephp["PHP file helpers.php"]:::outside
  php_app___Aroot__app___Pc_Pontracts["folder Contracts"]:::outside
  php_app___Aroot__app___Ph_Pttp["folder Http"]:::outside
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__app___Pp_Providers["service providers Providers"]:::outside
  php_app___Aroot__app___Ps_Pervices___Pb_Pilling["folder Billing"]:::this
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Ps_Pervices___Pb_Pilling
  php_app___Aroot__app___Pp_Providers --> php_app___Aroot__app___Ps_Pervices___Pb_Pilling
  php_app___Aroot__app___Ps_Pervices___Pb_Pilling -.-> php_app___Aroot__app__helpers_T2ephp
  php_app___Aroot__app___Ps_Pervices___Pb_Pilling --> php_app___Aroot__app___Pc_Pontracts
  php_app___Aroot__app___Ps_Pervices___Pb_Pilling --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ps_Pervices___Pb_Pilling --> outside_service__service_stripe
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 3 parts inside, 6 related parts outside and 9 relations.

```mermaid
flowchart TB
  php_app___Aroot__app__helpers_T2ephp["PHP file helpers.php"]:::outside
  php_app___Aroot__app___Pc_Pontracts["folder Contracts"]:::outside
  php_app___Aroot__app___Ph_Pttp["folder Http"]:::outside
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__app___Pp_Providers["service providers Providers"]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  subgraph php_app___Aroot__app___Ps_Pervices___Pb_Pilling ["folder Billing"]
    php_app___Aroot__app___Ps_Pervices___Pb_Pilling___Pr_Peceipt_T2ephp["PHP file Receipt.php"]
    php_app___Aroot__app___Ps_Pervices___Pb_Pilling___Pr_Pefund_Po_Prder_T2ephp["PHP file RefundOrder.php"]
    php_app___Aroot__app___Ps_Pervices___Pb_Pilling___Ps_Ptripe_Pg_Pateway_T2ephp["PHP file StripeGateway.php"]
  end
  php_app___Aroot__app___Ps_Pervices___Pb_Pilling___Pr_Peceipt_T2ephp -.-> php_app___Aroot__app__helpers_T2ephp
  php_app___Aroot__app___Ps_Pervices___Pb_Pilling___Pr_Peceipt_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ps_Pervices___Pb_Pilling___Pr_Pefund_Po_Prder_T2ephp --> php_app___Aroot__app___Ps_Pervices___Pb_Pilling___Pr_Peceipt_T2ephp
  php_app___Aroot__app___Ps_Pervices___Pb_Pilling___Pr_Pefund_Po_Prder_T2ephp --> php_app___Aroot__app___Pc_Pontracts
  php_app___Aroot__app___Ps_Pervices___Pb_Pilling___Pr_Pefund_Po_Prder_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ps_Pervices___Pb_Pilling___Ps_Ptripe_Pg_Pateway_T2ephp --> php_app___Aroot__app___Pc_Pontracts
  php_app___Aroot__app___Ps_Pervices___Pb_Pilling___Ps_Ptripe_Pg_Pateway_T2ephp --> outside_service__service_stripe
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Ps_Pervices___Pb_Pilling___Pr_Pefund_Po_Prder_T2ephp
  php_app___Aroot__app___Pp_Providers --> php_app___Aroot__app___Ps_Pervices___Pb_Pilling___Ps_Ptripe_Pg_Pateway_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `app/Services/Billing/RefundOrder.php`](+b+illing/+r+efund+o+rder~2ephp.md) · Text of this part for the test. · uses 3, used by 1
- [PHP file `app/Services/Billing/StripeGateway.php`](+b+illing/+s+tripe+g+ateway~2ephp.md) · Text of this part for the test. · uses 2, used by 1

### Row 2

- [PHP file `app/Services/Billing/Receipt.php`](+b+illing/+r+eceipt~2ephp.md) · Text of this part for the test. · uses 2, used by 1
