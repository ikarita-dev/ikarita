---
type: Part
title: "PHP file app/Contracts/Gateway.php"
description: "Text of this part for the test."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Laravel app `shop`](../../../@root.md) › [folder `app`](../../app.md) › [folder `app/Contracts`](../+c+ontracts.md) › PHP file `app/Contracts/Gateway.php`

# PHP file `app/Contracts/Gateway.php`

- Kind: PHP file
- Code: [`app/Contracts/Gateway.php`](../../../../../../app/Contracts/Gateway.php)

## What it does

The description file:

> Text of this part for the test.

Written by t/m on 2026-12-24, for commit 84036fe.

The doc comment:

> What the shop needs from a payment service.

## Entry points and pages

None.

## Uses

None.

## Used by

- [service providers `app/Providers`](../+p+roviders.md) · exact · 1 relation of a part inside · [`app/Providers/AppServiceProvider.php:5`](../../../../../../app/Providers/AppServiceProvider.php#L5)
- [folder `app/Services`](../+s+ervices.md) · exact · 2 relations of parts inside · [`app/Services/Billing/RefundOrder.php:5`](../../../../../../app/Services/Billing/RefundOrder.php#L5)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Pc_Pontracts___Pg_Pateway_T2ephp["PHP file Gateway.php"]:::this
  php_app___Aroot__app___Pp_Providers["service providers Providers"]:::outside
  php_app___Aroot__app___Ps_Pervices["folder Services"]:::outside
  php_app___Aroot__app___Pp_Providers --> php_app___Aroot__app___Pc_Pontracts___Pg_Pateway_T2ephp
  php_app___Aroot__app___Ps_Pervices --> php_app___Aroot__app___Pc_Pontracts___Pg_Pateway_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
