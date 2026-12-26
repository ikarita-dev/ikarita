---
type: Part
title: "Ruby file apps/help/app/models/faq.rb"
description: "The questions, from the content of all Apps."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `apps/help`](../../../apps-help.md) › [folder `apps/help/app`](../../app.md) › [Rails models `apps/help/app/models`](../models.md) › Ruby file `apps/help/app/models/faq.rb`

# Ruby file `apps/help/app/models/faq.rb`

- Kind: Ruby file
- Code: [`apps/help/app/models/faq.rb`](../../../../../../apps/help/app/models/faq.rb)

## What it does

> The questions, from the content of all Apps.

## Entry points and pages

None.

## Uses

- [content folder `content`](../../../../data-store/content-folder-content.md) · approximate · reads `content` · [`apps/help/app/models/faq.rb:4`](../../../../../../apps/help/app/models/faq.rb#L4)

## Used by

- [Rails controllers `apps/help/app/controllers`](../controllers.md) · approximate · 1 relation of a part inside · [`apps/help/app/controllers/faqs_controller.rb:4`](../../../../../../apps/help/app/controllers/faqs_controller.rb#L4)

## Addresses to check

- `/faqs`

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]:::outside
  ruby_app__apps_help__app__models__faq_T2erb["Ruby file faq.rb"]:::this
  ruby_app__apps_help__app__controllers["Rails controllers controllers"]:::outside
  ruby_app__apps_help__app__models__faq_T2erb -.-> data_store__content_folder_content
  ruby_app__apps_help__app__controllers -.-> ruby_app__apps_help__app__models__faq_T2erb
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
