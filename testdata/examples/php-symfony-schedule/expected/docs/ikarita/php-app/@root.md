---
type: Part
title: "Symfony app bikes"
description: "The bikes of a town: where they are and who repairs them."
x-ikarita-format: "1"
---

[Map](../README.md) › Symfony app `bikes`

# Symfony app `bikes`

- Kind: Symfony app
- Output: website
- Code: [`composer.json`](../../../composer.json)
- Tags: `symfony/framework-bundle`, `symfony/messenger`, `symfony/scheduler`

## What it does

The `description` in `composer.json`: The bikes of a town: where they are and who repairs them.

## Entry points and pages

- CLI `bikes:repair` · [PHP file `src/Command/RepairCommand.php`](@root/src/+c+ommand/+r+epair+c+ommand~2ephp.md) · [`src/Command/RepairCommand.php:11`](../../../src/Command/RepairCommand.php#L11)

## Uses

None.

## Used by

- [Symfony schedule `Cleaner::clean`](../job/symfony-schedule-+c+leaner~3a~3aclean.md) · exact · 1 relation of a part inside · [`src/Task/Cleaner.php:9`](../../../src/Task/Cleaner.php#L9)
- [Symfony schedule `CountBikes`](../job/symfony-schedule-+c+ount+b+ikes.md) · exact · 1 relation of a part inside · [`src/MainSchedule.php:22`](../../../src/MainSchedule.php#L22)
- [Symfony schedule `bikes:repair`](../job/symfony-schedule-bikes~3arepair.md) · exact · 1 relation of a part inside · [`src/Command/RepairCommand.php:10`](../../../src/Command/RepairCommand.php#L10)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot("Symfony app bikes · website"):::this
  job__symfony_schedule__Pc_Pleaner_T3a_T3aclean>"Symfony schedule Cleaner::clean"]
  job__symfony_schedule__Pc_Pount_Pb_Pikes>"Symfony schedule CountBikes"]
  job__symfony_schedule_bikes_T3arepair>"Symfony schedule bikes:repair"]
  job__symfony_schedule__Pc_Pleaner_T3a_T3aclean --> php_app___Aroot
  job__symfony_schedule__Pc_Pount_Pb_Pikes --> php_app___Aroot
  job__symfony_schedule_bikes_T3arepair --> php_app___Aroot
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 3 related parts outside and 3 relations.

```mermaid
flowchart TB
  job__symfony_schedule__Pc_Pleaner_T3a_T3aclean>"Symfony schedule Cleaner::clean"]:::outside
  job__symfony_schedule__Pc_Pount_Pb_Pikes>"Symfony schedule CountBikes"]:::outside
  job__symfony_schedule_bikes_T3arepair>"Symfony schedule bikes:repair"]:::outside
  subgraph php_app___Aroot ["Symfony app bikes · website"]
    php_app___Aroot__src["folder src"]
  end
  job__symfony_schedule__Pc_Pleaner_T3a_T3aclean --> php_app___Aroot__src
  job__symfony_schedule__Pc_Pount_Pb_Pikes --> php_app___Aroot__src
  job__symfony_schedule_bikes_T3arepair --> php_app___Aroot__src
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `src`](@root/src.md) · No description yet. · uses 0, used by 3
