---
type: Part
title: "PHP file src/Command/RepairCommand.php"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Symfony app `bikes`](../../../@root.md) › [folder `src`](../../src.md) › [Symfony commands `src/Command`](../+c+ommand.md) › PHP file `src/Command/RepairCommand.php`

# PHP file `src/Command/RepairCommand.php`

- Kind: PHP file
- Code: [`src/Command/RepairCommand.php`](../../../../../../src/Command/RepairCommand.php)

## What it does

No description yet.

## Entry points and pages

- CLI `bikes:repair` · [`src/Command/RepairCommand.php:11`](../../../../../../src/Command/RepairCommand.php#L11)

## Uses

None.

## Used by

- [Symfony schedule `bikes:repair`](../../../../job/symfony-schedule-bikes~3arepair.md) · exact · runs `App\Command\RepairCommand` · [`src/Command/RepairCommand.php:10`](../../../../../../src/Command/RepairCommand.php#L10)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__src___Pc_Pommand___Pr_Pepair_Pc_Pommand_T2ephp["PHP file RepairCommand.php"]:::this
  job__symfony_schedule_bikes_T3arepair>"Symfony schedule bikes:repair"]:::outside
  job__symfony_schedule_bikes_T3arepair --> php_app___Aroot__src___Pc_Pommand___Pr_Pepair_Pc_Pommand_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
