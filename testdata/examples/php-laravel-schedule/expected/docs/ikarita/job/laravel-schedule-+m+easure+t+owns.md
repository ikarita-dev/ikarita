---
type: Part
title: "Laravel schedule MeasureTowns"
description: "Laravel schedule."
x-ikarita-format: "1"
---

[Map](../README.md) › Laravel schedule `MeasureTowns`

# Laravel schedule `MeasureTowns`

- Kind: Laravel schedule
- Role: job
- Code: [`bootstrap/app.php:10`](../../../bootstrap/app.php#L10)

## What it does

- Schedule: `everyTenMinutes()`
- Schedule: `hourlyAt(15)`
- Class: `App\Jobs\MeasureTowns`
- Schedule file: [`bootstrap/app.php`](../../../bootstrap/app.php)
- Schedule file: [`routes/console.php`](../../../routes/console.php)

## Not known from the code

- Whether this schedule runs in production. A deploy can change it.
- Why the app needs this job, beyond what the description of the part that it runs says.
- What happens when the job fails.
- How important it is for the people who use the app.

## Uses

- [Laravel app `weather`](../php-app/@root.md) · exact · 1 relation of a part inside · [`bootstrap/app.php:10`](../../../bootstrap/app.php#L10)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  job__laravel_schedule__Pm_Peasure_Pt_Powns>"Laravel schedule MeasureTowns"]:::this
  php_app___Aroot("Laravel app weather · website")
  job__laravel_schedule__Pm_Peasure_Pt_Powns --> php_app___Aroot
  classDef this stroke-width:3px
```
