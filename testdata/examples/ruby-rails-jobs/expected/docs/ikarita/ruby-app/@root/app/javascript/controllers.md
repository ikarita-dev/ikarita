---
type: Part
title: "folder app/javascript/controllers"
description: "Registers the Stimulus controllers."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [browser code `app/javascript`](../javascript.md) › folder `app/javascript/controllers`

# folder `app/javascript/controllers`

- Kind: folder
- Code: [`app/javascript/controllers/index.js`](../../../../../../app/javascript/controllers/index.js)

## What it does

> Registers the Stimulus controllers.

## Entry points and pages

None.

## Uses

- [Rails controllers `app/controllers`](../controllers.md) · approximate · 2 relations of parts inside · [`app/javascript/controllers/reading_controller.js:4`](../../../../../../app/javascript/controllers/reading_controller.js#L4)

## Used by

- [JavaScript file `app/javascript/application.js`](application~2ejs.md) · exact · 1 relation of a part inside · [`app/javascript/application.js:4`](../../../../../../app/javascript/application.js#L4)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__javascript__application_T2ejs["JavaScript file application.js"]
  ruby_app___Aroot__app__javascript__controllers["folder controllers"]:::this
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  ruby_app___Aroot__app__javascript__application_T2ejs --> ruby_app___Aroot__app__javascript__controllers
  ruby_app___Aroot__app__javascript__controllers -.-> ruby_app___Aroot__app__controllers
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 3 parts inside, 2 related parts outside and 4 relations.

```mermaid
flowchart TB
  ruby_app___Aroot__app__javascript__application_T2ejs["JavaScript file application.js"]:::outside
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  subgraph ruby_app___Aroot__app__javascript__controllers ["folder controllers"]
    ruby_app___Aroot__app__javascript__controllers__application_T2ejs["JavaScript file application.js"]
    ruby_app___Aroot__app__javascript__controllers__index_T2ejs["JavaScript file index.js"]
    ruby_app___Aroot__app__javascript__controllers__reading_Ucontroller_T2ejs["JavaScript file reading_controller.js"]
  end
  ruby_app___Aroot__app__javascript__application_T2ejs --> ruby_app___Aroot__app__javascript__controllers__index_T2ejs
  ruby_app___Aroot__app__javascript__controllers__index_T2ejs --> ruby_app___Aroot__app__javascript__controllers__application_T2ejs
  ruby_app___Aroot__app__javascript__controllers__index_T2ejs --> ruby_app___Aroot__app__javascript__controllers__reading_Ucontroller_T2ejs
  ruby_app___Aroot__app__javascript__controllers__reading_Ucontroller_T2ejs -.-> ruby_app___Aroot__app__controllers
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [JavaScript file `app/javascript/controllers/index.js`](controllers/index~2ejs.md) · Registers the Stimulus controllers. · uses 2, used by 1

### Row 2

- [JavaScript file `app/javascript/controllers/application.js`](controllers/application~2ejs.md) · The Stimulus application. · uses 0, used by 1
- [JavaScript file `app/javascript/controllers/reading_controller.js`](controllers/reading_controller~2ejs.md) · No description in the code. · uses 1, used by 1
