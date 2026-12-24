---
type: Part
title: "Artisan commands app/Console/Commands"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Laravel app `weather`](../../../@root.md) › [folder `app`](../../app.md) › [folder `app/Console`](../+c+onsole.md) › Artisan commands `app/Console/Commands`

# Artisan commands `app/Console/Commands`

- Kind: Artisan commands
- Code: [`app/Console/Commands/WarnOfStorms.php`](../../../../../../app/Console/Commands/WarnOfStorms.php)

## What it does

No description yet.

## Entry points and pages

- CLI `storms:warn` · [PHP file `app/Console/Commands/WarnOfStorms.php`](+c+ommands/+w+arn+o+f+s+torms~2ephp.md) · [`app/Console/Commands/WarnOfStorms.php:10`](../../../../../../app/Console/Commands/WarnOfStorms.php#L10)

## Uses

None.

## Used by

- [Laravel schedule `storms:warn`](../../../../job/laravel-schedule-storms~3awarn.md) · exact · 1 relation of a part inside · [`routes/console.php:11`](../../../../../../routes/console.php#L11)

## Neighbours

```mermaid
flowchart TB
  job__laravel_schedule_storms_T3awarn>"Laravel schedule storms:warn"]:::outside
  php_app___Aroot__app___Pc_Ponsole___Pc_Pommands["Artisan commands Commands"]:::this
  job__laravel_schedule_storms_T3awarn --> php_app___Aroot__app___Pc_Ponsole___Pc_Pommands
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  job__laravel_schedule_storms_T3awarn>"Laravel schedule storms:warn"]:::outside
  subgraph php_app___Aroot__app___Pc_Ponsole___Pc_Pommands ["Artisan commands Commands"]
    php_app___Aroot__app___Pc_Ponsole___Pc_Pommands___Pw_Parn_Po_Pf_Ps_Ptorms_T2ephp["PHP file WarnOfStorms.php"]
  end
  job__laravel_schedule_storms_T3awarn --> php_app___Aroot__app___Pc_Ponsole___Pc_Pommands___Pw_Parn_Po_Pf_Ps_Ptorms_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `app/Console/Commands/WarnOfStorms.php`](+c+ommands/+w+arn+o+f+s+torms~2ephp.md) · Sends a warning to each town before a storm. · uses 0, used by 1
