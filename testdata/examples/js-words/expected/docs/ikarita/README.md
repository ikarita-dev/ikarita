---
type: Map
title: "Map of this repository"
description: "The map of the architecture of this repository, made from its code by ikarita."
x-ikarita-format: "1"
x-ikarita-version: "0.0.0"
---

# Map of this repository

ikarita writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `ikarita map`. Each part has a page. This page shows the parts at the top of the repository.

## What the map did not look for

- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- components and functions that the framework imports with no import line
  - [`nuxt/package.json`](../../nuxt/package.json)
- components that a template uses with no import line
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

55 of 55 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Angular app `angular`](js-app/angular.md) · [`angular/package.json`](../../angular/package.json)
- [Astro website `astro`](js-app/astro.md) · [`astro/package.json`](../../astro/package.json)
- [command-line program `cli`](js-app/cli.md) · [`cli/package.json`](../../cli/package.json)
- [Electron app `electron`](js-app/electron.md) · [`electron/package.json`](../../electron/package.json)
- [library `library`](js-app/library.md) · [`library/package.json`](../../library/package.json)
- [React Native app `native`](js-app/native.md) · [`native/package.json`](../../native/package.json)
- [Next.js app `next`](js-app/next.md) · [`next/package.json`](../../next/package.json)
- [Nuxt app `nuxt`](js-app/nuxt.md) · [`nuxt/package.json`](../../nuxt/package.json)
- [library `plugin`](js-app/plugin.md) · [`plugin/package.json`](../../plugin/package.json)
- [React Router app `react-router`](js-app/react~2drouter.md) · [`react-router/package.json`](../../react-router/package.json)
- [Node.js program `server`](js-app/server.md) · [`server/package.json`](../../server/package.json)
- [website `site`](js-app/site.md) · [`site/package.json`](../../site/package.json)
- [Svelte app `svelte`](js-app/svelte.md) · [`svelte/package.json`](../../svelte/package.json)
- [SvelteKit app `sveltekit`](js-app/sveltekit.md) · [`sveltekit/package.json`](../../sveltekit/package.json)
- [Vite website `vite`](js-app/vite.md) · [`vite/package.json`](../../vite/package.json)
- [Vue app `vue-cli`](js-app/vue~2dcli.md) · [`vue-cli/package.json`](../../vue-cli/package.json)
- [Worker `worker`](js-app/worker.md) · [`worker/package.json`](../../worker/package.json)
- [TypeScript file `angular/src/index.ts`](js-app/angular/src/index~2ets.md) · [`angular/src/index.ts`](../../angular/src/index.ts)
- [TypeScript file `astro/src/index.ts`](js-app/astro/src/index~2ets.md) · [`astro/src/index.ts`](../../astro/src/index.ts)
- [JavaScript file `cli/bin.js`](js-app/cli/bin~2ejs.md) · [`cli/bin.js`](../../cli/bin.js)
- [TypeScript file `cli/src/index.ts`](js-app/cli/src/index~2ets.md) · [`cli/src/index.ts`](../../cli/src/index.ts)
- [JavaScript file `electron/main.js`](js-app/electron/main~2ejs.md) · [`electron/main.js`](../../electron/main.js)
- [TypeScript file `electron/src/index.ts`](js-app/electron/src/index~2ets.md) · [`electron/src/index.ts`](../../electron/src/index.ts)
- [TypeScript file `library/src/index.ts`](js-app/library/src/index~2ets.md) · [`library/src/index.ts`](../../library/src/index.ts)
- [TypeScript file `native/src/index.ts`](js-app/native/src/index~2ets.md) · [`native/src/index.ts`](../../native/src/index.ts)
- [TypeScript file `next/src/index.ts`](js-app/next/src/index~2ets.md) · [`next/src/index.ts`](../../next/src/index.ts)
- [TypeScript file `nuxt/src/index.ts`](js-app/nuxt/src/index~2ets.md) · [`nuxt/src/index.ts`](../../nuxt/src/index.ts)
- [TypeScript file `plugin/src/index.ts`](js-app/plugin/src/index~2ets.md) · [`plugin/src/index.ts`](../../plugin/src/index.ts)
- [TypeScript file `react-router/src/index.ts`](js-app/react~2drouter/src/index~2ets.md) · [`react-router/src/index.ts`](../../react-router/src/index.ts)
- [TypeScript file `server/src/index.ts`](js-app/server/src/index~2ets.md) · [`server/src/index.ts`](../../server/src/index.ts)
- [TypeScript file `site/src/index.ts`](js-app/site/src/index~2ets.md) · [`site/src/index.ts`](../../site/src/index.ts)
- [Svelte component `svelte/src/App.svelte`](js-app/svelte/src/+a+pp~2esvelte.md) · [`svelte/src/App.svelte`](../../svelte/src/App.svelte)
- [JavaScript file `svelte/src/main.js`](js-app/svelte/src/main~2ejs.md) · [`svelte/src/main.js`](../../svelte/src/main.js)
- [TypeScript file `sveltekit/src/index.ts`](js-app/sveltekit/src/index~2ets.md) · [`sveltekit/src/index.ts`](../../sveltekit/src/index.ts)
- [TypeScript file `vite/src/index.ts`](js-app/vite/src/index~2ets.md) · [`vite/src/index.ts`](../../vite/src/index.ts)
- [Vue component `vue-cli/src/App.vue`](js-app/vue~2dcli/src/+a+pp~2evue.md) · [`vue-cli/src/App.vue`](../../vue-cli/src/App.vue)
- [JavaScript file `vue-cli/src/main.js`](js-app/vue~2dcli/src/main~2ejs.md) · [`vue-cli/src/main.js`](../../vue-cli/src/main.js)
- [TypeScript file `worker/src/index.ts`](js-app/worker/src/index~2ets.md) · [`worker/src/index.ts`](../../worker/src/index.ts)
- [folder `angular/src`](js-app/angular/src.md) · [`angular/src/index.ts`](../../angular/src/index.ts)
- [folder `astro/src`](js-app/astro/src.md) · [`astro/src/index.ts`](../../astro/src/index.ts)
- [folder `cli/src`](js-app/cli/src.md) · [`cli/src/index.ts`](../../cli/src/index.ts)
- [folder `electron/src`](js-app/electron/src.md) · [`electron/src/index.ts`](../../electron/src/index.ts)
- [folder `library/src`](js-app/library/src.md) · [`library/src/index.ts`](../../library/src/index.ts)
- [folder `native/src`](js-app/native/src.md) · [`native/src/index.ts`](../../native/src/index.ts)
- [folder `next/src`](js-app/next/src.md) · [`next/src/index.ts`](../../next/src/index.ts)
- [folder `nuxt/src`](js-app/nuxt/src.md) · [`nuxt/src/index.ts`](../../nuxt/src/index.ts)
- [folder `plugin/src`](js-app/plugin/src.md) · [`plugin/src/index.ts`](../../plugin/src/index.ts)
- [folder `react-router/src`](js-app/react~2drouter/src.md) · [`react-router/src/index.ts`](../../react-router/src/index.ts)
- [folder `server/src`](js-app/server/src.md) · [`server/src/index.ts`](../../server/src/index.ts)
- [folder `site/src`](js-app/site/src.md) · [`site/src/index.ts`](../../site/src/index.ts)
- [folder `svelte/src`](js-app/svelte/src.md) · [`svelte/src/App.svelte`](../../svelte/src/App.svelte)
- [folder `sveltekit/src`](js-app/sveltekit/src.md) · [`sveltekit/src/index.ts`](../../sveltekit/src/index.ts)
- [folder `vite/src`](js-app/vite/src.md) · [`vite/src/index.ts`](../../vite/src/index.ts)
- [folder `vue-cli/src`](js-app/vue~2dcli/src.md) · [`vue-cli/src/App.vue`](../../vue-cli/src/App.vue)
- [folder `worker/src`](js-app/worker/src.md) · [`worker/src/index.ts`](../../worker/src/index.ts)

## The top of the repository

The top of the repository has 17 parts and 0 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Angular app `angular`](js-app/angular.md) · website · No description yet. · uses 0, used by 0
- [Astro website `astro`](js-app/astro.md) · No description yet. · uses 0, used by 0
- [command-line program `cli`](js-app/cli.md) · No description yet. · uses 0, used by 0
- [Electron app `electron`](js-app/electron.md) · desktop app · No description yet. · uses 0, used by 0
- [library `library`](js-app/library.md) · No description yet. · uses 0, used by 0
- [React Native app `native`](js-app/native.md) · No description yet. · uses 0, used by 0

### Row 2

- [Next.js app `next`](js-app/next.md) · website · No description yet. · uses 0, used by 0
- [Nuxt app `nuxt`](js-app/nuxt.md) · website · No description yet. · uses 0, used by 0
- [library `plugin`](js-app/plugin.md) · No description yet. · uses 0, used by 0
- [React Router app `react-router`](js-app/react~2drouter.md) · website · No description yet. · uses 0, used by 0
- [Node.js program `server`](js-app/server.md) · No description yet. · uses 0, used by 0
- [website `site`](js-app/site.md) · No description yet. · uses 0, used by 0

### Row 3

- [Svelte app `svelte`](js-app/svelte.md) · website · No description yet. · uses 0, used by 0
- [SvelteKit app `sveltekit`](js-app/sveltekit.md) · website · No description yet. · uses 0, used by 0
- [Vite website `vite`](js-app/vite.md) · No description yet. · uses 0, used by 0
- [Vue app `vue-cli`](js-app/vue~2dcli.md) · website · No description yet. · uses 0, used by 0
- [Worker `worker`](js-app/worker.md) · website · No description yet. · uses 0, used by 0
