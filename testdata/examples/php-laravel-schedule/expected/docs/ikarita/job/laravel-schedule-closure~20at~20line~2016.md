---
type: Part
title: "Laravel schedule closure at line 16"
description: "Laravel schedule."
x-ikarita-format: "1"
---

[Map](../README.md) › Laravel schedule `closure at line 16`

# Laravel schedule `closure at line 16`

- Kind: Laravel schedule
- Role: job
- Code: [`routes/console.php:16`](../../../routes/console.php#L16)

## What it does

- Schedule: `cron('0 2 * * *')`
- Schedule file: [`routes/console.php`](../../../routes/console.php)

## Not known from the code

- Whether this schedule runs in production. A deploy can change it.
- Why the app needs this job, beyond what the description of the part that it runs says.
- What happens when the job fails.
- How important it is for the people who use the app.

## Uses

- [Laravel app `weather`](../php-app/@root.md) · exact · 1 relation of a part inside · [`routes/console.php:16`](../../../routes/console.php#L16)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  job__laravel_schedule_closure_T20at_T20line_T2016>"Laravel schedule closure at line 16"]:::this
  php_app___Aroot("Laravel app weather · website")
  job__laravel_schedule_closure_T20at_T20line_T2016 --> php_app___Aroot
  classDef this stroke-width:3px
```
