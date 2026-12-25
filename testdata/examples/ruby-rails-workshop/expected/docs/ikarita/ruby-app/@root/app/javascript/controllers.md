---
type: Part
title: "folder app/javascript/controllers"
description: "Loads each controller of this folder."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [browser code `app/javascript`](../javascript.md) › folder `app/javascript/controllers`

# folder `app/javascript/controllers`

- Kind: folder
- Code: [`app/javascript/controllers/index.js`](../../../../../../app/javascript/controllers/index.js)

## What it does

> Loads each controller of this folder.

## Entry points and pages

None.

## Uses

None.

## Used by

- [JavaScript file `app/javascript/application.js`](application~2ejs.md) · exact · 1 relation of a part inside · [`app/javascript/application.js:3`](../../../../../../app/javascript/application.js#L3)
- [templates `app/views`](../views.md) · exact · 2 relations of parts inside · [`app/views/customers/index.html.erb:5`](../../../../../../app/views/customers/index.html.erb#L5)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__javascript__application_T2ejs["JavaScript file application.js"]
  ruby_app___Aroot__app__javascript__controllers["folder controllers"]:::this
  ruby_app___Aroot__app__views["templates views"]:::outside
  ruby_app___Aroot__app__javascript__application_T2ejs --> ruby_app___Aroot__app__javascript__controllers
  ruby_app___Aroot__app__views --> ruby_app___Aroot__app__javascript__controllers
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 4 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  ruby_app___Aroot__app__javascript__application_T2ejs["JavaScript file application.js"]:::outside
  subgraph ruby_app___Aroot__app__javascript__controllers ["folder controllers"]
    ruby_app___Aroot__app__javascript__controllers__application_T2ejs["JavaScript file application.js"]
    ruby_app___Aroot__app__javascript__controllers__fitted_Uparts_Ucontroller_T2ejs["JavaScript file fitted_parts_controller.js"]
    ruby_app___Aroot__app__javascript__controllers__index_T2ejs["JavaScript file index.js"]
    ruby_app___Aroot__app__javascript__controllers__search_Ucontroller_T2ejs["JavaScript file search_controller.js"]
  end
  ruby_app___Aroot__app__javascript__application_T2ejs --> ruby_app___Aroot__app__javascript__controllers__index_T2ejs
  ruby_app___Aroot__app__javascript__controllers__index_T2ejs --> ruby_app___Aroot__app__javascript__controllers__application_T2ejs
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [JavaScript file `app/javascript/controllers/fitted_parts_controller.js`](controllers/fitted_parts_controller~2ejs.md) · Adds an empty row for one more part to the form of a repair. · uses 0, used by 0
- [JavaScript file `app/javascript/controllers/index.js`](controllers/index~2ejs.md) · Loads each controller of this folder. · uses 1, used by 1
- [JavaScript file `app/javascript/controllers/search_controller.js`](controllers/search_controller~2ejs.md) · Sends the search form a moment after the last key. · uses 0, used by 0

### Row 2

- [JavaScript file `app/javascript/controllers/application.js`](controllers/application~2ejs.md) · Starts Stimulus for the other controllers. · uses 0, used by 1
