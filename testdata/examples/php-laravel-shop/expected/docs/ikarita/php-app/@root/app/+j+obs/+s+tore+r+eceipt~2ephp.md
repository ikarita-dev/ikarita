---
type: Part
title: "PHP file app/Jobs/StoreReceipt.php"
description: "Keeps the PDF of a receipt in the object storage."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Laravel app `shop`](../../../@root.md) › [folder `app`](../../app.md) › [queued jobs `app/Jobs`](../+j+obs.md) › PHP file `app/Jobs/StoreReceipt.php`

# PHP file `app/Jobs/StoreReceipt.php`

- Kind: PHP file
- Code: [`app/Jobs/StoreReceipt.php`](../../../../../../app/Jobs/StoreReceipt.php)

## What it does

> Keeps the PDF of a receipt in the object storage.

## Entry points and pages

None.

## Uses

None.

## Used by

- [event listeners `app/Listeners`](../+l+isteners.md) · exact · 1 relation of a part inside · [`app/Listeners/SendReceipt.php:6`](../../../../../../app/Listeners/SendReceipt.php#L6)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Pj_Pobs___Ps_Ptore_Pr_Peceipt_T2ephp["PHP file StoreReceipt.php"]:::this
  php_app___Aroot__app___Pl_Pisteners["event listeners Listeners"]:::outside
  php_app___Aroot__app___Pl_Pisteners --> php_app___Aroot__app___Pj_Pobs___Ps_Ptore_Pr_Peceipt_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
