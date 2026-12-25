---
type: Part
title: "Rails models apps/help/app/models"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `apps/help`](../../apps-help.md) › [folder `apps/help/app`](../app.md) › Rails models `apps/help/app/models`

# Rails models `apps/help/app/models`

- Kind: Rails models
- Code: [`apps/help/app/models/faq.rb`](../../../../../apps/help/app/models/faq.rb)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [content folder `content`](../../../data-store/content-folder-content.md) · approximate · reads `content`, 1 relation of a part inside · [`apps/help/app/models/faq.rb:4`](../../../../../apps/help/app/models/faq.rb#L4)

## Used by

- [Rails controllers `apps/help/app/controllers`](controllers.md) · approximate · 1 relation of a part inside · [`apps/help/app/controllers/faqs_controller.rb:4`](../../../../../apps/help/app/controllers/faqs_controller.rb#L4)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]:::outside
  ruby_app__apps_help__app__controllers["Rails controllers controllers"]
  ruby_app__apps_help__app__models["Rails models models"]:::this
  ruby_app__apps_help__app__controllers -.-> ruby_app__apps_help__app__models
  ruby_app__apps_help__app__models -.-> data_store__content_folder_content
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]:::outside
  ruby_app__apps_help__app__controllers["Rails controllers controllers"]:::outside
  subgraph ruby_app__apps_help__app__models ["Rails models models"]
    ruby_app__apps_help__app__models__faq_T2erb["Ruby file faq.rb"]
  end
  ruby_app__apps_help__app__models__faq_T2erb -.-> data_store__content_folder_content
  ruby_app__apps_help__app__controllers -.-> ruby_app__apps_help__app__models__faq_T2erb
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `apps/help/app/models/faq.rb`](models/faq~2erb.md) · The questions, from the content of all Apps. · uses 1, used by 1
