---
type: Part
title: "folder app/Contracts"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Laravel app `shop`](../../@root.md) › [folder `app`](../app.md) › folder `app/Contracts`

# folder `app/Contracts`

- Kind: folder
- Code: [`app/Contracts/Gateway.php`](../../../../../app/Contracts/Gateway.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

- [service providers `app/Providers`](+p+roviders.md) · exact · 1 relation of a part inside · [`app/Providers/AppServiceProvider.php:5`](../../../../../app/Providers/AppServiceProvider.php#L5)
- [folder `app/Services`](+s+ervices.md) · exact · 2 relations of parts inside · [`app/Services/Billing/RefundOrder.php:5`](../../../../../app/Services/Billing/RefundOrder.php#L5)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Pc_Pontracts["folder Contracts"]:::this
  php_app___Aroot__app___Pp_Providers["service providers Providers"]
  php_app___Aroot__app___Ps_Pervices["folder Services"]
  php_app___Aroot__app___Pp_Providers --> php_app___Aroot__app___Pc_Pontracts
  php_app___Aroot__app___Ps_Pervices --> php_app___Aroot__app___Pc_Pontracts
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  php_app___Aroot__app___Pp_Providers["service providers Providers"]:::outside
  php_app___Aroot__app___Ps_Pervices["folder Services"]:::outside
  subgraph php_app___Aroot__app___Pc_Pontracts ["folder Contracts"]
    php_app___Aroot__app___Pc_Pontracts___Pg_Pateway_T2ephp["PHP file Gateway.php"]
  end
  php_app___Aroot__app___Pp_Providers --> php_app___Aroot__app___Pc_Pontracts___Pg_Pateway_T2ephp
  php_app___Aroot__app___Ps_Pervices --> php_app___Aroot__app___Pc_Pontracts___Pg_Pateway_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `app/Contracts/Gateway.php`](+c+ontracts/+g+ateway~2ephp.md) · What the shop needs from a payment service. · uses 0, used by 2
