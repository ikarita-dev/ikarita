---
type: Part
title: "PHP file app/Console/Commands/WarnOfStorms.php"
description: "Sends a warning to each town before a storm."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Laravel app `weather`](../../../../@root.md) › [folder `app`](../../../app.md) › [folder `app/Console`](../../+c+onsole.md) › [Artisan commands `app/Console/Commands`](../+c+ommands.md) › PHP file `app/Console/Commands/WarnOfStorms.php`

# PHP file `app/Console/Commands/WarnOfStorms.php`

- Kind: PHP file
- Code: [`app/Console/Commands/WarnOfStorms.php`](../../../../../../../app/Console/Commands/WarnOfStorms.php)

## What it does

> Sends a warning to each town before a storm.

## Entry points and pages

- CLI `storms:warn` · [`app/Console/Commands/WarnOfStorms.php:10`](../../../../../../../app/Console/Commands/WarnOfStorms.php#L10)

## Uses

None.

## Used by

- [Laravel schedule `storms:warn`](../../../../../job/laravel-schedule-storms~3awarn.md) · exact · runs `storms:warn --loud` · [`routes/console.php:11`](../../../../../../../routes/console.php#L11)

## Neighbours

```mermaid
flowchart TB
  job__laravel_schedule_storms_T3awarn>"Laravel schedule storms:warn"]:::outside
  php_app___Aroot__app___Pc_Ponsole___Pc_Pommands___Pw_Parn_Po_Pf_Ps_Ptorms_T2ephp["PHP file WarnOfStorms.php"]:::this
  job__laravel_schedule_storms_T3awarn --> php_app___Aroot__app___Pc_Ponsole___Pc_Pommands___Pw_Parn_Po_Pf_Ps_Ptorms_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
