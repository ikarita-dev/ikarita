---
type: Part
title: "folder app/Services"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Laravel app `shop`](../../@root.md) › [folder `app`](../app.md) › folder `app/Services`

# folder `app/Services`

- Kind: folder
- Code: [`app/Services/Billing/Receipt.php`](../../../../../app/Services/Billing/Receipt.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [PHP file `app/helpers.php`](helpers~2ephp.md) · approximate · 1 relation of a part inside · [`app/Services/Billing/Receipt.php:16`](../../../../../app/Services/Billing/Receipt.php#L16)
- [folder `app/Contracts`](+c+ontracts.md) · exact · 2 relations of parts inside · [`app/Services/Billing/RefundOrder.php:5`](../../../../../app/Services/Billing/RefundOrder.php#L5)
- [Eloquent models `app/Models`](+m+odels.md) · exact · 2 relations of parts inside · [`app/Services/Billing/Receipt.php:5`](../../../../../app/Services/Billing/Receipt.php#L5)

Indirect: 1 more part, through the parts above.

## Used by

- [folder `app/Http`](+h+ttp.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/OrderController.php:7`](../../../../../app/Http/Controllers/OrderController.php#L7)
- [service providers `app/Providers`](+p+roviders.md) · exact · 1 relation of a part inside · [`app/Providers/AppServiceProvider.php:6`](../../../../../app/Providers/AppServiceProvider.php#L6)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app__helpers_T2ephp["PHP file helpers.php"]
  php_app___Aroot__app___Pc_Pontracts["folder Contracts"]
  php_app___Aroot__app___Ph_Pttp["folder Http"]
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]
  php_app___Aroot__app___Pp_Providers["service providers Providers"]
  php_app___Aroot__app___Ps_Pervices["folder Services"]:::this
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Ps_Pervices
  php_app___Aroot__app___Pp_Providers --> php_app___Aroot__app___Ps_Pervices
  php_app___Aroot__app___Ps_Pervices -.-> php_app___Aroot__app__helpers_T2ephp
  php_app___Aroot__app___Ps_Pervices --> php_app___Aroot__app___Pc_Pontracts
  php_app___Aroot__app___Ps_Pervices --> php_app___Aroot__app___Pm_Podels
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 5 related parts outside and 5 relations.

```mermaid
flowchart TB
  php_app___Aroot__app__helpers_T2ephp["PHP file helpers.php"]:::outside
  php_app___Aroot__app___Pc_Pontracts["folder Contracts"]:::outside
  php_app___Aroot__app___Ph_Pttp["folder Http"]:::outside
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__app___Pp_Providers["service providers Providers"]:::outside
  subgraph php_app___Aroot__app___Ps_Pervices ["folder Services"]
    php_app___Aroot__app___Ps_Pervices___Pb_Pilling["folder Billing"]
  end
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Ps_Pervices___Pb_Pilling
  php_app___Aroot__app___Pp_Providers --> php_app___Aroot__app___Ps_Pervices___Pb_Pilling
  php_app___Aroot__app___Ps_Pervices___Pb_Pilling -.-> php_app___Aroot__app__helpers_T2ephp
  php_app___Aroot__app___Ps_Pervices___Pb_Pilling --> php_app___Aroot__app___Pc_Pontracts
  php_app___Aroot__app___Ps_Pervices___Pb_Pilling --> php_app___Aroot__app___Pm_Podels
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `app/Services/Billing`](+s+ervices/+b+illing.md) · No description yet. · uses 3, used by 2
