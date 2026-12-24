---
type: Part
title: "queued jobs app/Jobs"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Laravel app `weather`](../../@root.md) › [folder `app`](../app.md) › queued jobs `app/Jobs`

# queued jobs `app/Jobs`

- Kind: queued jobs
- Code: [`app/Jobs/MeasureTowns.php`](../../../../../app/Jobs/MeasureTowns.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Laravel schedule `MeasureTowns`](../../../job/laravel-schedule-+m+easure+t+owns.md) · exact · 1 relation of a part inside · [`bootstrap/app.php:10`](../../../../../bootstrap/app.php#L10)

## Neighbours

```mermaid
flowchart TB
  job__laravel_schedule__Pm_Peasure_Pt_Powns>"Laravel schedule MeasureTowns"]:::outside
  php_app___Aroot__app___Pj_Pobs["queued jobs Jobs"]:::this
  job__laravel_schedule__Pm_Peasure_Pt_Powns --> php_app___Aroot__app___Pj_Pobs
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  job__laravel_schedule__Pm_Peasure_Pt_Powns>"Laravel schedule MeasureTowns"]:::outside
  subgraph php_app___Aroot__app___Pj_Pobs ["queued jobs Jobs"]
    php_app___Aroot__app___Pj_Pobs___Pm_Peasure_Pt_Powns_T2ephp["PHP file MeasureTowns.php"]
  end
  job__laravel_schedule__Pm_Peasure_Pt_Powns --> php_app___Aroot__app___Pj_Pobs___Pm_Peasure_Pt_Powns_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `app/Jobs/MeasureTowns.php`](+j+obs/+m+easure+t+owns~2ephp.md) · Asks each town for its temperature. · uses 0, used by 1
