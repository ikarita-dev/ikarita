---
type: Part
title: "JavaScript file app/javascript/application.js"
description: "The entry of the browser code."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [browser code `app/javascript`](../javascript.md) › JavaScript file `app/javascript/application.js`

# JavaScript file `app/javascript/application.js`

- Kind: JavaScript file
- Code: [`app/javascript/application.js`](../../../../../../app/javascript/application.js)

## What it does

> The entry of the browser code.

## Entry points and pages

None.

## Uses

- [folder `app/javascript/controllers`](controllers.md) · exact · 1 relation of a part inside · [`app/javascript/application.js:4`](../../../../../../app/javascript/application.js#L4)
- [analytics service `PostHog`](../../../../outside-service/service-posthog.md) · exact · package `posthog-js` · [`app/javascript/application.js:3`](../../../../../../app/javascript/application.js#L3)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__javascript__application_T2ejs["JavaScript file application.js"]:::this
  ruby_app___Aroot__app__javascript__controllers["folder controllers"]
  outside_service__service_posthog[/"analytics service PostHog"/]:::outside
  ruby_app___Aroot__app__javascript__application_T2ejs --> ruby_app___Aroot__app__javascript__controllers
  ruby_app___Aroot__app__javascript__application_T2ejs --> outside_service__service_posthog
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
