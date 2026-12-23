---
type: Part
title: "Symfony schedule CountBikes"
description: "Symfony schedule."
x-ikarita-format: "1"
---

[Map](../README.md) › Symfony schedule `CountBikes`

# Symfony schedule `CountBikes`

- Kind: Symfony schedule
- Role: job
- Code: [`src/MainSchedule.php:22`](../../../src/MainSchedule.php#L22)

## What it does

- Schedule: `0 5 * * 1`
- Schedule: `10 minutes`
- Class: `App\Message\CountBikes`
- Schedule file: [`src/MainSchedule.php`](../../../src/MainSchedule.php)

## Not known from the code

- Whether this schedule runs in production. A deploy can change it.
- Why the app needs this job, beyond what the description of the part that it runs says.
- What happens when the job fails.
- How important it is for the people who use the app.

## Uses

- [Symfony app `bikes`](../php-app/@root.md) · exact · 1 relation of a part inside · [`src/MainSchedule.php:22`](../../../src/MainSchedule.php#L22)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot("Symfony app bikes · website")
  job__symfony_schedule__Pc_Pount_Pb_Pikes>"Symfony schedule CountBikes"]:::this
  job__symfony_schedule__Pc_Pount_Pb_Pikes --> php_app___Aroot
  classDef this stroke-width:3px
```
