---
type: Part
title: "templates templates/email"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [CakePHP app `garden`](../../@root.md) › [templates `templates`](../templates.md) › templates `templates/email`

# templates `templates/email`

- Kind: templates
- Code: [`templates/email/html/bed_free.php`](../../../../../templates/email/html/bed_free.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

- [folder `src`](../src.md) · exact · 2 relations of parts inside · [`src/Mailer/BedMailer.php:12`](../../../../../src/Mailer/BedMailer.php#L12)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__src["folder src"]:::outside
  php_app___Aroot__templates__email["templates email"]:::this
  php_app___Aroot__src --> php_app___Aroot__templates__email
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  php_app___Aroot__src["folder src"]:::outside
  subgraph php_app___Aroot__templates__email ["templates email"]
    php_app___Aroot__templates__email__html["templates html"]
    php_app___Aroot__templates__email__text["templates text"]
  end
  php_app___Aroot__src --> php_app___Aroot__templates__email__html
  php_app___Aroot__src --> php_app___Aroot__templates__email__text
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [templates `templates/email/html`](email/html.md) · Templates: files `1 .php`. · uses 0, used by 1
- [templates `templates/email/text`](email/text.md) · Templates: files `1 .php`. · uses 0, used by 1
