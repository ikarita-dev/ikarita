---
type: Part
title: "JavaScript file app/javascript/controllers/index.js"
description: "Registers the Stimulus controllers."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Rails app `.`](../../../../@root.md) › [folder `app`](../../../app.md) › [browser code `app/javascript`](../../javascript.md) › [folder `app/javascript/controllers`](../controllers.md) › JavaScript file `app/javascript/controllers/index.js`

# JavaScript file `app/javascript/controllers/index.js`

- Kind: JavaScript file
- Code: [`app/javascript/controllers/index.js`](../../../../../../../app/javascript/controllers/index.js)

## What it does

> Registers the Stimulus controllers.

## Entry points and pages

None.

## Uses

- [JavaScript file `app/javascript/controllers/application.js`](application~2ejs.md) · exact · import · [`app/javascript/controllers/index.js:2`](../../../../../../../app/javascript/controllers/index.js#L2)
- [JavaScript file `app/javascript/controllers/reading_controller.js`](reading_controller~2ejs.md) · exact · import · [`app/javascript/controllers/index.js:3`](../../../../../../../app/javascript/controllers/index.js#L3)

Indirect: 1 more part, through the parts above.

## Used by

- [JavaScript file `app/javascript/application.js`](../application~2ejs.md) · exact · import · [`app/javascript/application.js:4`](../../../../../../../app/javascript/application.js#L4)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__javascript__application_T2ejs["JavaScript file application.js"]:::outside
  ruby_app___Aroot__app__javascript__controllers__application_T2ejs["JavaScript file application.js"]
  ruby_app___Aroot__app__javascript__controllers__index_T2ejs["JavaScript file index.js"]:::this
  ruby_app___Aroot__app__javascript__controllers__reading_Ucontroller_T2ejs["JavaScript file reading_controller.js"]
  ruby_app___Aroot__app__javascript__application_T2ejs --> ruby_app___Aroot__app__javascript__controllers__index_T2ejs
  ruby_app___Aroot__app__javascript__controllers__index_T2ejs --> ruby_app___Aroot__app__javascript__controllers__application_T2ejs
  ruby_app___Aroot__app__javascript__controllers__index_T2ejs --> ruby_app___Aroot__app__javascript__controllers__reading_Ucontroller_T2ejs
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
