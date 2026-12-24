---
type: Part
title: "PHP file app/Jobs/MeasureTowns.php"
description: "Asks each town for its temperature."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Laravel app `weather`](../../../@root.md) › [folder `app`](../../app.md) › [queued jobs `app/Jobs`](../+j+obs.md) › PHP file `app/Jobs/MeasureTowns.php`

# PHP file `app/Jobs/MeasureTowns.php`

- Kind: PHP file
- Code: [`app/Jobs/MeasureTowns.php`](../../../../../../app/Jobs/MeasureTowns.php)

## What it does

> Asks each town for its temperature.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Laravel schedule `MeasureTowns`](../../../../job/laravel-schedule-+m+easure+t+owns.md) · exact · runs `App\Jobs\MeasureTowns` · [`bootstrap/app.php:10`](../../../../../../bootstrap/app.php#L10)

## Neighbours

```mermaid
flowchart TB
  job__laravel_schedule__Pm_Peasure_Pt_Powns>"Laravel schedule MeasureTowns"]:::outside
  php_app___Aroot__app___Pj_Pobs___Pm_Peasure_Pt_Powns_T2ephp["PHP file MeasureTowns.php"]:::this
  job__laravel_schedule__Pm_Peasure_Pt_Powns --> php_app___Aroot__app___Pj_Pobs___Pm_Peasure_Pt_Powns_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
