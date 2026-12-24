---
type: Part
title: "CakePHP app reading-room"
description: "A reading room: its books, its members and its loans."
x-ikarita-format: "1"
---

[Map](../README.md) › CakePHP app `reading-room`

# CakePHP app `reading-room`

- Kind: CakePHP app
- Output: website
- Code: [`composer.json`](../../../composer.json)
- Tags: `cakephp/cakephp`

## What it does

The `description` in `composer.json`: A reading room: its books, its members and its loans.

Not on the map: 1 script, 1 configuration file.

## Entry points and pages

- REST `ANY /` · [PHP file `src/Controller/BooksController.php`](@root/src/+c+ontroller/+b+ooks+c+ontroller~2ephp.md) · [`src/Controller/BooksController.php:21`](../../../src/Controller/BooksController.php#L21)
- REST `ANY /admin/reports` · [PHP file `src/Controller/Admin/ReportsController.php`](@root/src/+c+ontroller/+a+dmin/+r+eports+c+ontroller~2ephp.md) · [`src/Controller/Admin/ReportsController.php:12`](../../../src/Controller/Admin/ReportsController.php#L12)
- REST `ANY /books` · [PHP file `src/Controller/BooksController.php`](@root/src/+c+ontroller/+b+ooks+c+ontroller~2ephp.md) · [`src/Controller/BooksController.php:21`](../../../src/Controller/BooksController.php#L21)
- REST `ANY /books/{id}` · [PHP file `src/Controller/BooksController.php`](@root/src/+c+ontroller/+b+ooks+c+ontroller~2ephp.md) · [`src/Controller/BooksController.php:26`](../../../src/Controller/BooksController.php#L26)
- REST `ANY /books/{id}/label` · [PHP file `src/Controller/BooksController.php`](@root/src/+c+ontroller/+b+ooks+c+ontroller~2ephp.md) · [`src/Controller/BooksController.php:38`](../../../src/Controller/BooksController.php#L38)
- REST `ANY /books/{id}/lend` · [PHP file `src/Controller/BooksController.php`](@root/src/+c+ontroller/+b+ooks+c+ontroller~2ephp.md) · [`src/Controller/BooksController.php:32`](../../../src/Controller/BooksController.php#L32)
- REST `ANY /members` · [PHP file `src/Controller/MembersController.php`](@root/src/+c+ontroller/+m+embers+c+ontroller~2ephp.md) · [`src/Controller/MembersController.php:10`](../../../src/Controller/MembersController.php#L10)
- REST `ANY /members/{id}` · [PHP file `src/Controller/MembersController.php`](@root/src/+c+ontroller/+m+embers+c+ontroller~2ephp.md) · [`src/Controller/MembersController.php:15`](../../../src/Controller/MembersController.php#L15)
- REST `ANY /notes` · [PHP file `src/Controller/NotesController.php`](@root/src/+c+ontroller/+n+otes+c+ontroller~2ephp.md) · [`src/Controller/NotesController.php:10`](../../../src/Controller/NotesController.php#L10)
- Page `Admin/Reports/index.php` · [PHP file `src/Controller/Admin/ReportsController.php`](@root/src/+c+ontroller/+a+dmin/+r+eports+c+ontroller~2ephp.md) · [`templates/Admin/Reports/index.php`](../../../templates/Admin/Reports/index.php)
- Page `Books/index.php` · [PHP file `src/Controller/BooksController.php`](@root/src/+c+ontroller/+b+ooks+c+ontroller~2ephp.md) · [`templates/Books/index.php`](../../../templates/Books/index.php)
- Page `Books/label.php` · [PHP file `src/Controller/BooksController.php`](@root/src/+c+ontroller/+b+ooks+c+ontroller~2ephp.md) · [`templates/Books/label.php`](../../../templates/Books/label.php)
- Page `Books/view.php` · [PHP file `src/Controller/BooksController.php`](@root/src/+c+ontroller/+b+ooks+c+ontroller~2ephp.md) · [`templates/Books/view.php`](../../../templates/Books/view.php)
- Page `Members/index.php` · [PHP file `src/Controller/MembersController.php`](@root/src/+c+ontroller/+m+embers+c+ontroller~2ephp.md) · [`templates/Members/index.php`](../../../templates/Members/index.php)
- Page `Members/view.php` · [PHP file `src/Controller/MembersController.php`](@root/src/+c+ontroller/+m+embers+c+ontroller~2ephp.md) · [`templates/Members/view.php`](../../../templates/Members/view.php)
- Page `Notes/index.php` · [PHP file `src/Controller/NotesController.php`](@root/src/+c+ontroller/+n+otes+c+ontroller~2ephp.md) · [`templates/Notes/index.php`](../../../templates/Notes/index.php)

## Uses

- [MySQL database `MySQL`](../data-store/database-mysql.md) · exact · 4 relations of parts inside · [`src/Model/Table/BooksTable.php:5`](../../../src/Model/Table/BooksTable.php#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]
  php_app___Aroot("CakePHP app reading-room · website"):::this
  php_app___Aroot --> data_store__database_mysql
  classDef this stroke-width:3px
```

## Inside

This part has 4 parts inside, 1 related part outside and 5 relations.

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  subgraph php_app___Aroot ["CakePHP app reading-room · website"]
    php_app___Aroot__config["settings config"]
    php_app___Aroot__src["folder src"]
    php_app___Aroot__webroot["static folder webroot"]
    php_app___Aroot__templates["templates templates"]
  end
  php_app___Aroot__config --> php_app___Aroot__src
  php_app___Aroot__src -.-> php_app___Aroot__config
  php_app___Aroot__src --> data_store__database_mysql
  php_app___Aroot__src --> php_app___Aroot__templates
  php_app___Aroot__templates --> php_app___Aroot__webroot
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [settings `config`](@root/config.md) · Settings: files `1 .php`. · uses 1, used by 1

### Row 2

- [folder `src`](@root/src.md) · No description yet. · uses 3, used by 1

### Row 3

- [static folder `webroot`](@root/webroot.md) · Static folder: files `1 .css`. · uses 0, used by 1
- [templates `templates`](@root/templates.md) · Templates: files `11 .php`. · uses 1, used by 1
