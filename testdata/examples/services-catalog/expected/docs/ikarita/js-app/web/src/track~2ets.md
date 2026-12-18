---
type: Part
title: "TypeScript file web/src/track.ts"
description: "Counts the visits of the shop."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Vite website `web`](../../web.md) › [folder `web/src`](../src.md) › TypeScript file `web/src/track.ts`

# TypeScript file `web/src/track.ts`

- Kind: TypeScript file
- Code: [`web/src/track.ts`](../../../../../web/src/track.ts)

## What it does

> Counts the visits of the shop.

## Entry points and pages

None.

## Uses

- [analytics service `PostHog`](../../../outside-service/service-posthog.md) · exact · package `posthog-js` · [`web/src/track.ts:2`](../../../../../web/src/track.ts#L2)

## Used by

- [TypeScript file `web/src/main.ts`](main~2ets.md) · exact · import · [`web/src/main.ts:4`](../../../../../web/src/main.ts#L4)

## Neighbours

```mermaid
flowchart TB
  js_app__web__src__main_T2ets["TypeScript file main.ts"]
  js_app__web__src__track_T2ets["TypeScript file track.ts"]:::this
  outside_service__service_posthog[/"analytics service PostHog"/]:::outside
  js_app__web__src__main_T2ets --> js_app__web__src__track_T2ets
  js_app__web__src__track_T2ets --> outside_service__service_posthog
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
