---
type: Part
title: "Ruby file app/models/faq.rb"
description: "One question with its answer, from the content folder."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails models `app/models`](../models.md) › Ruby file `app/models/faq.rb`

# Ruby file `app/models/faq.rb`

- Kind: Ruby file
- Code: [`app/models/faq.rb`](../../../../../../app/models/faq.rb)

## What it does

> One question with its answer, from the content folder.

## Entry points and pages

None.

## Uses

- [content folder `content`](../../../../data-store/content-folder-content.md) · approximate · reads `content` · [`app/models/faq.rb:6`](../../../../../../app/models/faq.rb#L6)

## Used by

- [Rails controllers `app/controllers`](../controllers.md) · approximate · 1 relation of a part inside · [`app/controllers/faqs_controller.rb:4`](../../../../../../app/controllers/faqs_controller.rb#L4)

## Addresses to check

- `/faqs`

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]:::outside
  ruby_app___Aroot__app__models__faq_T2erb["Ruby file faq.rb"]:::this
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  ruby_app___Aroot__app__models__faq_T2erb -.-> data_store__content_folder_content
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models__faq_T2erb
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
