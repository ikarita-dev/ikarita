---
type: Part
title: "Laravel schedule storms:warn"
description: "Laravel schedule."
x-ikarita-format: "1"
---

[Map](../README.md) › Laravel schedule `storms:warn`

# Laravel schedule `storms:warn`

- Kind: Laravel schedule
- Role: job
- Code: [`routes/console.php:11`](../../../routes/console.php#L11)

## What it does

- Schedule: `dailyAt('03:10')`
- Schedule: `weekly()->mondays()->at('13:00')`
- Command: `storms:warn`
- Command: `storms:warn --loud`
- Environment: `production`
- Schedule file: [`routes/console.php`](../../../routes/console.php)

## Not known from the code

- Whether this schedule runs in production. A deploy can change it.
- Why the app needs this job, beyond what the description of the part that it runs says.
- What happens when the job fails.
- How important it is for the people who use the app.

## Uses

- [Laravel app `weather`](../php-app/@root.md) · exact · 1 relation of a part inside · [`routes/console.php:11`](../../../routes/console.php#L11)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  job__laravel_schedule_storms_T3awarn>"Laravel schedule storms:warn"]:::this
  php_app___Aroot("Laravel app weather · website")
  job__laravel_schedule_storms_T3awarn --> php_app___Aroot
  classDef this stroke-width:3px
```
