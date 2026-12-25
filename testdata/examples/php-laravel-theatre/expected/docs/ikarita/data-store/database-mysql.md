---
type: Part
title: "MySQL database MySQL"
description: "MySQL database."
x-ikarita-format: "1"
---

[Map](../README.md) › MySQL database `MySQL`

# MySQL database `MySQL`

- Kind: MySQL database
- Code: [`app/Http/Controllers/AccountController.php:6`](../../../app/Http/Controllers/AccountController.php#L6)

## Used for

`theatre › app › Http › Controllers ›`

- [PHP file `app/Http/Controllers/AccountController.php`](../php-app/@root/app/+h+ttp/+c+ontrollers/+a+ccount+c+ontroller~2ephp.md): Shows a person their tickets. Package `laravel/framework`.
- [PHP file `app/Http/Controllers/ShowController.php`](../php-app/@root/app/+h+ttp/+c+ontrollers/+s+how+c+ontroller~2ephp.md): Shows the programme of the theatre. Package `laravel/framework`.

`theatre › app › Models ›`

- [PHP file `app/Models/LogEntry.php`](../php-app/@root/app/+m+odels/+l+og+e+ntry~2ephp.md): No description yet. Package `laravel/framework`.
- [PHP file `app/Models/Record.php`](../php-app/@root/app/+m+odels/+r+ecord~2ephp.md): What each thing of the theatre has: a history. Package `laravel/framework`.
- [PHP file `app/Models/Seat.php`](../php-app/@root/app/+m+odels/+s+eat~2ephp.md): No description yet. Package `laravel/framework`.
- [PHP file `app/Models/Setting.php`](../php-app/@root/app/+m+odels/+s+etting~2ephp.md): No description yet. Package `laravel/framework`.
- [PHP file `app/Models/Stage.php`](../php-app/@root/app/+m+odels/+s+tage~2ephp.md): No description yet. Package `laravel/framework`.
- [PHP file `app/Models/Tag.php`](../php-app/@root/app/+m+odels/+t+ag~2ephp.md): No description yet. Package `laravel/framework`.
- [PHP file `app/Models/User.php`](../php-app/@root/app/+m+odels/+u+ser~2ephp.md): No description yet. Package `laravel/framework`.

## What it does

- Package: `laravel/framework in composer.json`
- engine by default (the environment can change it): [`config/database.php:4`](../../../config/database.php#L4)

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [Laravel app `theatre`](../php-app/@root.md) · exact · 9 relations of parts inside · [`app/Http/Controllers/AccountController.php:6`](../../../app/Http/Controllers/AccountController.php#L6)

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::this
  php_app___Aroot("Laravel app theatre · website")
  php_app___Aroot --> data_store__database_mysql
  classDef this stroke-width:3px
```
