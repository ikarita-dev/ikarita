---
type: Part
title: "Ruby file app/helpers/application_helper.rb"
description: "Writes amounts of money and dates for the pages."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [view helpers `app/helpers`](../helpers.md) › Ruby file `app/helpers/application_helper.rb`

# Ruby file `app/helpers/application_helper.rb`

- Kind: Ruby file
- Code: [`app/helpers/application_helper.rb`](../../../../../../app/helpers/application_helper.rb)

## What it does

> Writes amounts of money and dates for the pages.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Rails mailers `app/mailers`](../mailers.md) · approximate · 1 relation of a part inside · [`app/mailers/application_mailer.rb:3`](../../../../../../app/mailers/application_mailer.rb#L3)

## Addresses to check

- `/`, `/bikes/:id`, `/invoices`, `/invoices/:id`, `/parts`, `/repairs`, `/repairs/:id`, `/repairs/:id/finish`, `/repairs/:repair_id/invoice`

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__helpers__application_Uhelper_T2erb["Ruby file application_helper.rb"]:::this
  ruby_app___Aroot__app__mailers["Rails mailers mailers"]:::outside
  ruby_app___Aroot__app__mailers -.-> ruby_app___Aroot__app__helpers__application_Uhelper_T2erb
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
