---
type: Part
title: "browser code app/javascript"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `.`](../../@root.md) › [folder `app`](../app.md) › browser code `app/javascript`

# browser code `app/javascript`

- Kind: browser code
- Code: [`app/javascript/application.js`](../../../../../app/javascript/application.js)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

- [templates `app/views`](views.md) · exact · 3 relations of parts inside · [`app/views/customers/index.html.erb:5`](../../../../../app/views/customers/index.html.erb#L5)

Indirect: 5 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__javascript["browser code javascript"]:::this
  ruby_app___Aroot__app__views["templates views"]
  ruby_app___Aroot__app__views --> ruby_app___Aroot__app__javascript
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  ruby_app___Aroot__app__views["templates views"]:::outside
  subgraph ruby_app___Aroot__app__javascript ["browser code javascript"]
    ruby_app___Aroot__app__javascript__application_T2ejs["JavaScript file application.js"]
    ruby_app___Aroot__app__javascript__controllers["folder controllers"]
  end
  ruby_app___Aroot__app__javascript__application_T2ejs --> ruby_app___Aroot__app__javascript__controllers
  ruby_app___Aroot__app__views --> ruby_app___Aroot__app__javascript__controllers
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [JavaScript file `app/javascript/application.js`](javascript/application~2ejs.md) · Starts Turbo and the controllers of the pages. · uses 1, used by 0

### Row 2

- [folder `app/javascript/controllers`](javascript/controllers.md) · Loads each controller of this folder. · uses 0, used by 2
