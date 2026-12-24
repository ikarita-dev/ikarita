---
type: Part
title: "folder app"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Laravel app `weather`](../@root.md) › folder `app`

# folder `app`

- Kind: folder
- Code: [`app/Console/Commands/WarnOfStorms.php`](../../../../app/Console/Commands/WarnOfStorms.php)

## What it does

No description yet.

## Entry points and pages

- CLI `storms:warn` · [PHP file `app/Console/Commands/WarnOfStorms.php`](app/+c+onsole/+c+ommands/+w+arn+o+f+s+torms~2ephp.md) · [`app/Console/Commands/WarnOfStorms.php:10`](../../../../app/Console/Commands/WarnOfStorms.php#L10)

## Uses

None.

## Used by

- [Laravel schedule `MeasureTowns`](../../job/laravel-schedule-+m+easure+t+owns.md) · exact · 1 relation of a part inside · [`bootstrap/app.php:10`](../../../../bootstrap/app.php#L10)
- [Laravel schedule `storms:warn`](../../job/laravel-schedule-storms~3awarn.md) · exact · 1 relation of a part inside · [`routes/console.php:11`](../../../../routes/console.php#L11)

## Neighbours

```mermaid
flowchart TB
  job__laravel_schedule__Pm_Peasure_Pt_Powns>"Laravel schedule MeasureTowns"]:::outside
  job__laravel_schedule_storms_T3awarn>"Laravel schedule storms:warn"]:::outside
  php_app___Aroot__app["folder app"]:::this
  job__laravel_schedule__Pm_Peasure_Pt_Powns --> php_app___Aroot__app
  job__laravel_schedule_storms_T3awarn --> php_app___Aroot__app
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  job__laravel_schedule__Pm_Peasure_Pt_Powns>"Laravel schedule MeasureTowns"]:::outside
  job__laravel_schedule_storms_T3awarn>"Laravel schedule storms:warn"]:::outside
  subgraph php_app___Aroot__app ["folder app"]
    php_app___Aroot__app___Pc_Ponsole["folder Console"]
    php_app___Aroot__app___Pj_Pobs["queued jobs Jobs"]
  end
  job__laravel_schedule__Pm_Peasure_Pt_Powns --> php_app___Aroot__app___Pj_Pobs
  job__laravel_schedule_storms_T3awarn --> php_app___Aroot__app___Pc_Ponsole
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `app/Console`](app/+c+onsole.md) · No description yet. · uses 0, used by 1
- [queued jobs `app/Jobs`](app/+j+obs.md) · No description yet. · uses 0, used by 1
