---
type: Part
title: "content folder content"
description: "Content folder: files `1 .md, 1 .yml`."
x-ikarita-format: "1"
---

[Map](../README.md) › content folder `content`

# content folder `content`

- Kind: content folder
- Code: [`content/`](../../../content/)

## Used for

`@school/lessons ›`

- [JavaScript file `packages/lessons/index.js`](../js-app/packages-lessons/index~2ejs.md): No description yet. Reads `content`.

`help › app › models ›`

- [Ruby file `apps/help/app/models/faq.rb`](../ruby-app/apps-help/app/models/faq~2erb.md): The questions, from the content of all Apps. Reads `content`.

## What it does

- Files: `1 .md, 1 .yml`
- Folders: `lessons`
- Shown at (approximate): `/learn, GET /faqs`

## Uses

None.

## Used by

- [library `packages/lessons`](../js-app/packages-lessons.md) · approximate · reads `content`, 1 relation of a part inside · [`packages/lessons/index.js:5`](../../../packages/lessons/index.js#L5)
- [Rails app `apps/help`](../ruby-app/apps-help.md) · approximate · reads `content`, 1 relation of a part inside · [`apps/help/app/models/faq.rb:4`](../../../apps/help/app/models/faq.rb#L4)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]:::this
  js_app__packages_lessons("library packages/lessons")
  ruby_app__apps_help("Rails app apps/help · website")
  js_app__packages_lessons -.-> data_store__content_folder_content
  ruby_app__apps_help -.-> data_store__content_folder_content
  classDef this stroke-width:3px
```
