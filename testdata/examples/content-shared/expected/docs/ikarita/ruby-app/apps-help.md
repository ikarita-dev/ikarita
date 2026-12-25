---
type: Part
title: "Rails app apps/help"
description: "The help desk of the shop."
x-ikarita-format: "1"
---

[Map](../README.md) › Rails app `apps/help`

# Rails app `apps/help`

- Kind: Rails app
- Output: website
- Code: [`apps/help/config/application.rb`](../../../apps/help/config/application.rb)
- Tags: `rails`
- Module: `Help`

## What it does

> The help desk of the shop.

## Entry points and pages

- REST `GET /faqs` · [Ruby file `apps/help/app/controllers/faqs_controller.rb`](apps-help/app/controllers/faqs_controller~2erb.md) · [`apps/help/app/controllers/faqs_controller.rb:3`](../../../apps/help/app/controllers/faqs_controller.rb#L3)

## Uses

- [content folder `content`](../data-store/content-folder-content.md) · approximate · reads `content`, 1 relation of a part inside · [`apps/help/app/models/faq.rb:4`](../../../apps/help/app/models/faq.rb#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]
  ruby_app__apps_help("Rails app apps/help · website"):::this
  ruby_app__apps_help -.-> data_store__content_folder_content
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]:::outside
  subgraph ruby_app__apps_help ["Rails app apps/help · website"]
    ruby_app__apps_help__config["settings config"]
    ruby_app__apps_help__app["folder app"]
  end
  ruby_app__apps_help__config --> ruby_app__apps_help__app
  ruby_app__apps_help__app -.-> data_store__content_folder_content
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [settings `apps/help/config`](apps-help/config.md) · Settings: files `1 .rb`. · uses 1, used by 0

### Row 2

- [folder `apps/help/app`](apps-help/app.md) · No description yet. · uses 1, used by 1
