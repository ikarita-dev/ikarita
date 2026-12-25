---
type: Part
title: "templates app/views/layouts"
description: "Templates: files `1 .erb`."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [templates `app/views`](../views.md) › templates `app/views/layouts`

# templates `app/views/layouts`

- Kind: templates
- Code: [`app/views/layouts/`](../../../../../../app/views/layouts/)

## What it does

- Files: `1 .erb`

## Entry points and pages

None.

## Uses

None.

## Used by

- [templates `app/views/pages`](pages.md) · exact · includes `layouts/application.html.erb` · [`app/views/pages/about.html.erb`](../../../../../../app/views/pages/about.html.erb)
- [templates `app/views/patients`](patients.md) · exact · includes `layouts/application.html.erb` · [`app/views/patients/edit.html.erb`](../../../../../../app/views/patients/edit.html.erb)

Indirect: 1 more part, through the parts above.

## Addresses to check

- `application.html.erb`: `/`, `/about`, `/patients`, `/patients/:id`, `/patients/:id/edit`

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__views__layouts["templates layouts"]:::this
  ruby_app___Aroot__app__views__pages["templates pages"]
  ruby_app___Aroot__app__views__patients["templates patients"]
  ruby_app___Aroot__app__views__pages --> ruby_app___Aroot__app__views__layouts
  ruby_app___Aroot__app__views__patients --> ruby_app___Aroot__app__views__layouts
  classDef this stroke-width:3px
```
