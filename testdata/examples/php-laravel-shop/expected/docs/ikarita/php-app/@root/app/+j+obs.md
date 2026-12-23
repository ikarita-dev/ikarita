---
type: Part
title: "queued jobs app/Jobs"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Laravel app `shop`](../../@root.md) › [folder `app`](../app.md) › queued jobs `app/Jobs`

# queued jobs `app/Jobs`

- Kind: queued jobs
- Code: [`app/Jobs/StoreReceipt.php`](../../../../../app/Jobs/StoreReceipt.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

- [event listeners `app/Listeners`](+l+isteners.md) · exact · 1 relation of a part inside · [`app/Listeners/SendReceipt.php:6`](../../../../../app/Listeners/SendReceipt.php#L6)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Pj_Pobs["queued jobs Jobs"]:::this
  php_app___Aroot__app___Pl_Pisteners["event listeners Listeners"]
  php_app___Aroot__app___Pl_Pisteners --> php_app___Aroot__app___Pj_Pobs
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  php_app___Aroot__app___Pl_Pisteners["event listeners Listeners"]:::outside
  subgraph php_app___Aroot__app___Pj_Pobs ["queued jobs Jobs"]
    php_app___Aroot__app___Pj_Pobs___Ps_Ptore_Pr_Peceipt_T2ephp["PHP file StoreReceipt.php"]
  end
  php_app___Aroot__app___Pl_Pisteners --> php_app___Aroot__app___Pj_Pobs___Ps_Ptore_Pr_Peceipt_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `app/Jobs/StoreReceipt.php`](+j+obs/+s+tore+r+eceipt~2ephp.md) · Keeps the PDF of a receipt in the object storage. · uses 0, used by 1
