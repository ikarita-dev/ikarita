---
type: Spec
title: "ikarita spec 31e — the PHP reader, release B: routes, views and commands"
description: "How release B of the PHP reader reads the routes of Laravel (routes/*.php), Symfony (the attribute Route, routes.yaml, routes.php) and CakePHP (config/routes.php with its fallbacks) into REST entry points on the controller files, lists the Blade, Twig and CakePHP templates and the Inertia pages that a controller renders as its pages, and lists the commands of the three frameworks as CLI entry points; with the forms that give nothing and their entries. The fifth of seven files on the PHP reader; the owner accepted the plan on 2026-12-23."
tags: [ikarita, spec, php, issue-9]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-27T01:27:19+09:00" }
---

This file is the fifth of seven files on the PHP reader (release B,
`0.1.0-alpha.21`). It
needs release A (31a to 31d). **Built** on the branch `feat/php-b`
(2026-12-24), as this file says. The code is in `crates/reader-php/src/`
(`routes/`, `views.rs`, `commands.rs`, `entry_points.rs`, `parse/eval.rs`,
`parse/script.rs`, `parse/members.rs`, `parse/annotation.rs`). It answers "what can a user reach, and which
code answers it?".

# The rule for each route

As for Rails (27e, D415) and Next.js (22c, D312), a route is an item of
its part, not a box (D576).

- **The item:** an entry point of the interface `rest`, label `<METHOD>
  <path>`, one item for each method. The path has `/` before it and is as
  the framework writes it: `/orders/{order}`, `/orders/{id?}` (D313). A
  condition inside the braces is left out: `{page<\d+>?1}` gives `{page?}`.
- **The owner** is the file of the controller class, found with the
  resolution of 31c. The **place** is the line of the method that answers
  (`__invoke` for a controller with one action), else the line of the
  class.
- **A route with code in the route file** (a closure) and a route that
  gives a template with no controller: the owner is the App, and the place
  is the line of the route (D577). The person sees that the route exists
  and where its code is.
- A route whose controller is not a kept file: no item, and the entry
  `routes whose controller is not on the map` (27e).
- **A part of the path that is not a fixed text shows as `…`** (D650):
  `Route::get(config('shop.path') . '/map')` gives `GET /…/map`. The entry
  `routes whose path is not a fixed text` (27e) names its line. The path is
  never wrong, and the person sees that the route exists. The same for a
  method: `… /orders`.
- A redirect gives no item and no entry.
- An `if` around routes: both branches count.
- The limit is the `Budget` of 03c for each App.

**From the path of a request** (33a), the route file of CakePHP and the folder
`routes/` of Laravel are the part `route-file`, with an exact line to each file
that answers a route, and an entry point has the page that its route shows.

With the owner known, the App box gets the badge `REST`, and the card of
each controller lists its routes. No line goes from a route file to the
controllers in a Symfony app: the route file is configuration (31b).

# Laravel

**The files.** The arguments `web`, `api` and `then` of `withRouting` in
`bootstrap/app.php` (Laravel 11 and later), the calls `group(base_path(
'routes/x.php'))` there and in `app/Providers/RouteServiceProvider.php`
(before Laravel 11), and each `require __DIR__.'/x.php'` of a route file.
With none of these, `routes/web.php` and `routes/api.php`. As built (D651):
each `*ServiceProvider.php` counts, also with `loadRoutesFrom` in a package
of the repository; `routes/ai.php` counts with `laravel/mcp`; `health:` of
`withRouting` is a route of the App. A file of `routes/` that no code loads
gives the entry `route files that no code loads by a fixed path`. The routes of
the `api` file get the prefix `/api`, or the text of `apiPrefix`.

| Form | Gives |
| --- | --- |
| `Route::get`, `post`, `put`, `patch`, `delete`, `options`, `query` with a path and a target | one route |
| `Route::match(['get', 'post'], …)`; `Route::any` | one for each method; `ANY` |
| A target `[OrderController::class, 'show']`, `OrderController::class`, `'OrderController@show'` (with the namespace of the group), a Livewire class | the class |
| `Route::resource('orders', X::class)` | `index`, `create`, `store`, `show`, `edit`, `update` (`PUT` and `PATCH`), `destroy`; `apiResource` with no `create` and `edit` |
| `Route::resources([…])`, `apiResources`, `softDeletableResources` | the same for each item |
| `->only`, `->except`, `->parameters`, `->shallow`, `'orders.lines'` (nested) | as Laravel |
| `Route::singleton`, `apiSingleton`, `->creatable`, `->destroyable` | as Laravel |
| `prefix`, `controller`, `namespace` with `->group(function …)`, nested; `middleware`, `name`, `domain`, `where` | the first three change the route; the others pass through |
| `Route::view('/about', 'about')`, `Route::inertia` | `GET /about` of the App, and the view as its page |
| `Route::fallback(X)` | `GET /*` of its target |
| `Route::prefix('x')->get(…)` with no group | the prefix goes before the one of the group, as Laravel does; before a `resource` it does nothing |
| `Volt::route`, `Route::livewire` | `GET` of the class of the component, with its view; of the App when the component is a Blade file, or when the map does not find it ([33b](/spec/33b-request-map-work.md), D1060) |

The parameter of a resource is the singular of its last word
(`photos` → `{photo}`), with `-` as `_`. The reader uses the inflection
rules of 27e (D414, D586). A singular that the copy does not know changes
only the text in the braces, never the owner.

**Not read:** the routes that a package adds (`Auth::routes`,
`Mcp::web`, Folio): the entry `routes that a package adds`, at its line. A
package that needs no line in the code (Filament, Nova) has no entry. In two public Laravel apps, 1 184 of 1 188 targets of a verb route
are the list form `[X::class, 'y']`.

# Symfony

| Source | Gives |
| --- | --- |
| `#[Route('/orders', methods: ['GET'])]` on a method of a kept class of the App; `path:` as a name; several attributes on one method | one route for each attribute and method; no `methods` gives `ANY` |
| `#[Route('/admin')]` on the class | the prefix of each route in it; on a class with `__invoke` and no other route, the route |
| `path: ['en' => '/a', 'fr' => '/b']` | one route for each text |
| `config/routes.yaml` and each `.yaml` file in `config/routes/`: an item with `path` and `controller` (`App\C::m`), `methods` | one route |
| the same, an item with `resource` and `prefix` | the prefix of the attribute routes in that folder. `routing.controllers` is each controller |
| `config/routes.php` with `Routes::config([…])` or `$routes->add('n', '/p')->controller([X::class, 'm'])` | one route |
| `template:` in place of `controller:` | a route of the App, and the template as its page |

- The attribute is the class `Symfony\Component\Routing\Attribute\Route`
  (before Symfony 6.4, `Annotation\Route`), found by its full name.
  Symfony reads only the first class of a file, and so does the reader.
- An item below `when@dev` counts, as both branches of an `if`.
- **A comment `@Route("/x", methods={"GET"})`** directly above a method or a
  class (before PHP 8) counts as the attribute, with `@Method`,
  `@Template` and `@Rest\Get` (D655). A comment with no method below it
  gives none.
- `#[ApiResource]` of API Platform, a `resource` of a bundle and one that
  is the name of a service: the entry `routes that a package adds`. Below
  `when@dev` it gives no entry.
- **The prefix** (D652) comes from the `resource` that loads the folder of
  the controller. A controller that no `resource` names starts with `…`.
- `configureRoutes` of `src/Kernel.php` and `app/config/routing.yml`
  (before Symfony 4) count too. An abstract class gives no route.

# CakePHP

The files are `config/routes.php` and the `config/routes.php` of each
plugin of the App, and each file that one of them includes with a fixed
path (`__DIR__ . '/routes/api.php'`, `CONFIG . 'routes/api.php'`, D735).

| Form | Gives |
| --- | --- |
| `connect('/x', ['controller' => 'Orders', 'action' => 'view'])`, `connect('/x', 'Orders::view')` | one route; `->setMethods([…])` and `_method` give the methods, else `ANY` |
| `get`, `post`, `put`, `patch`, `delete`, `options`, `head` | one route of that method |
| `scope('/p', …)`, `prefix('Admin', …)`, `plugin('Shop', …)`, with `path` | the path; a prefix is also a folder: `src/Controller/Admin/OrdersController.php` |
| `resources('Orders')` with `only`, `map`, `path`, `prefix`, nested | `GET /orders`, `GET /orders/{id}`, `POST /orders`, `PUT` and `PATCH /orders/{id}`, `DELETE /orders/{id}` |
| `redirect` | nothing |
| **`fallbacks()`** | the routes of each controller, below |

**The fallbacks are most of the routes of many apps**, because the
skeleton has them. The manual says that `fallbacks` is equal to
`/{controller}` and `/{controller}/{action}/*`. So for each controller of
the scope, each public method that the class declares itself gives one
item: `ANY /orders` for `index`, `ANY /order-items/view-all/*` for
`viewAll`. The names are in the form of `DashedRoute`. These methods give
none: a name that starts with `_`, `initialize`, `beforeFilter`,
`beforeRender`, `beforeRedirect` and `afterFilter`. A base controller (31c)
gives none.

As built (D653): `{controller}` and `{action}` in a `connect` do the same
as the fallbacks. The names follow the route class of the scope
(`DashedRoute`, `InflectedRoute`, else as the class writes them). `routes()`
of the plugin class counts, as the `config/routes.php` of a plugin at any
depth of `plugins/`.

**The keys of a path** (D730). These forms give the same routes:

| Form | Where it is a key |
| --- | --- |
| `/{controller}/{action}/*` | CakePHP 3, 4 and 5 |
| `/:controller/:action/*`, also with the options `'controller' => ':controller'`, `'action' => ':action'` | CakePHP 3 and 4, in a path with no `{name}`; in CakePHP 5 a fixed text |
| `{prefix}` and `{plugin}` | the same |

A key wins over the option with its name. A pattern that is a list of words
(`['action' => 'view|edit']`, `setPatterns`) keeps only these words; each
other pattern keeps all. `routeClass` in the options is the class of that
route. A prefix in small letters (`admins`) is the folder `Admins`, and with
`DashedRoute` the target `order-items` is `OrderItems`.

**Which route answers** (D731, D732). CakePHP tries the route with the
longest fixed start first, then the order of the code; the first one that
fits the path wins, also when its controller does not exist. So a route of a
key or of the fallbacks is not on the map when another route always answers
its path: `/pages/*` hides `/pages/display/*`. A route with a pattern, a
host, a method or a branch around it hides nothing. An action with two paths
that both work shows both. `index` shows as `/orders/index/*` only when no
shorter route reaches it.

**A scope with no `/`** (D733): `scope('admins', …)` at the root gives no
route, because CakePHP never reaches it.

**A name that no address reaches** (D736): `DashedRoute` reads `add-agency`
and `add_agency` as the action `addAgency`, also in the options of a
`connect`. So a method `add_agency` has no route with that class. With
`InflectedRoute` and `Route` it has one (`/orders/add_agency/*`).

**What the map says** when it finds no way in:

| Case | Entry |
| --- | --- |
| A controller that no route reaches, in an app with routes (D734) | `controllers that no route of the map reaches` |
| A target that the code makes when it runs, or that the map does not have | `routes whose controller is not on the map` |
| An action whose name `DashedRoute` changes (D736) | `actions whose name no address reaches: DashedRoute of CakePHP changes it` |
| `require $file` | `requires whose path is not a fixed text` |

An action that comes from a base class or from a trait still gives no route
(D653). A project with its own function for `connect` gives none either; its
controllers then have the first entry. Three public apps were counted by
hand on 2026-12-24, public actions with a route before and after: Tatoeba
(CakePHP 4) 177 and 190 of 190; Croogo (CakePHP 3) 157 and 157 of 179, the
other ones are behind a function of its own or in an example folder, and one
has no route; Passbolt (CakePHP 5) 272 and 272 of 280, the other ones are
seven methods that are no action and one controller that no route names.

# Views (D578)

A view is an item of the interface `page` on the file that renders it, as
the views of Rails (D416). It is no box, and there is no line (confirmed by
the owner on 2026-12-23). Reason: the
views folder of a real app has hundreds of files, and a person asks "which
views does this controller show?", which the card answers. From 33a, the folders of the templates are parts
with one line, `shows`, and a view is still no box.

| Framework | The code | The file | Label |
| --- | --- | --- | --- |
| Laravel | `view('orders.show')`, `View::make`, `response()->view`, `->markdown('mail.receipt')`, `new Content(view: 'mail.receipt')` | `resources/views/orders/show.blade.php` (or `.php`) | `orders/show.blade.php` |
| Laravel with Inertia | `Inertia::render('Orders/Show')`, `inertia('Orders/Show')` | `resources/js/Pages/` or `resources/js/pages/`, with `.vue`, `.tsx`, `.jsx`, `.ts`, `.js` or `.svelte` | `Orders/Show.vue` |
| Symfony | `$this->render('order/show.html.twig')`, `renderView`, `renderBlock`, `#[Template('…')]`, `htmlTemplate('…')` | `templates/order/show.html.twig` | `order/show.html.twig` |
| CakePHP | each public action: `view()` of `OrdersController`; `render('x')` and `setTemplate('x')` | `templates/Orders/view.php`, with the prefix folder; CakePHP 3: `src/Template/Orders/view.ctp` | `Orders/view.php` |

- **This is exact:** the text of the code names the file, and the file is
  in the tree. In two public Laravel apps, 358 of 375 calls of `view` have
  a fixed text.
- A name that is not a fixed text gives the entry `views with a name that
  is not a fixed text`, at the first of each file.
- A view of a package (`mail::message`, `@App/x.html.twig`) gives nothing.
- A view that no code names (a layout, a partial, a component) is no item.
  **The content of a template is not read:** `@extends`, `@include`,
  `<x-alert>`, `{% include %}`, `$this->element()` and links. The general
  entry `the content of Blade, Twig and PHP templates` says it.
- **A changed view** marks the part that owns its file (31b): today the
  App. The same is true for Rails. A rule for both comes after release B.

# Commands (D579)

A command is an entry point of the interface `cli` on its file. Label: the
name of the command.

| Framework | The name |
| --- | --- |
| Laravel | the first word of `$signature` or of `#[Signature('orders:close {id}')]`; `Artisan::command('x', function …)` in `routes/console.php`: the owner is the App |
| Symfony | `#[AsCommand(name: 'app:close')]`, on a class or a method; `$defaultName` |
| CakePHP | the name of `$commands->add('x', X::class)`; else `defaultName()` with a fixed text; else the class name without `Command`, with `_` (`CloseOrdersCommand` → `close_orders`) |

A name that is not a fixed text shows as `…`, with the entry `commands with
a name that is not a fixed text` (D654). For CakePHP this is also the case
when a base class of the app has `defaultName()`. `setName('x')` of an old
Symfony command and `protected $name` of Laravel count too.

A description of the command (`$description`, `#[Description]`) is not the
description of the part: it is a text for the terminal (D562 stays).

# The order of work

Each slice ends with a commit and with passing tests.

| # | Slice | Its proof |
| --- | --- | --- |
| 1 | **The shared code** (D586). The inflection rules and the YAML subset move from the Ruby reader to `ikarita-jsonc`; the subset learns a one-line list and a one-line mapping as values | Each example of Ruby is as before |
| 2 | **The parse.** The calls of a route file with their chains, closures, arrays and paths; the methods, the attributes, the views and the command names of a kept file | The unit tests of each form |
| 3 | **The routes of Laravel** | `php-laravel-routes` |
| 4 | **The routes of Symfony** | `php-symfony-routes` |
| 5 | **The routes of CakePHP,** with the fallbacks | `php-cakephp-routes` |
| 6 | **The views** of the three frameworks and of Inertia | the same three examples |
| 7 | **The commands** | the same three examples |
| 8 | **The end.** The speed test, the real apps with a count of found, missing and wrong routes, the pictures 20 and later, the README, the guide, `llms.txt`, 31g and the rows of the other specs | All tests, also the browser suite in three engines |

# What release B adds to the lists

- **Patterns** (03c): `laravel-route`, `symfony-route`, `cakephp-route`
  (`rest`); `laravel-view`, `inertia-page`, `symfony-template`,
  `cakephp-template` (`page`); `laravel-command`, `symfony-command`,
  `cakephp-command` (`cli`).
- **Shared code** (D586): the inflection rules and the YAML subset of the
  Ruby reader move to one shared place; the YAML subset learns a one-line
  list as a value (`methods: [GET, HEAD]`).
- **Examples:** `php-laravel-routes`, `php-symfony-routes`,
  `php-cakephp-routes` and `php-cakephp-colon-keys` show each form of the
  tables above.
- **The proof on real apps** (2026-12-24), with lists that the projects
  publish: BookStack (its API page) 87 of 87 routes, wallabag (its API
  page) 30 of 30, Passbolt (its OpenAPI file) 37 of 37, one of them as
  `/comments/{model}/{id}`. A scan of all their route files with regular
  expressions gave the same routes as the map: Monica 1 179, BookStack 350,
  wallabag 164, the demo of Symfony 19, Passbolt 345. No route was missing
  and no path was wrong.
- **Tests:** each row; the parameter of a resource; a prefix in a prefix;
  a controller in a plugin and in a package of the repository; the
  fallbacks with a base controller; a route file with an error.
- **The speed:** the test of 31d also has 2 997 routes and 666 views.
  Measured on 2026-12-24 in the release build: 1.02 to 1.16 s for the first
  run in the new repository of the test, and 0.66 s for the next runs (0.59
  s with release A on the same files). So the first run is a little over the
  goal of 1 second of D318. A large public app takes 5 % more time than with
  release A.
- **The binary:** 19 775 040 bytes, 0.47 MB more than release A.

# Related

- [The relations](/spec/31c-php-relations.md), [release C](/spec/31f-php-jobs-addresses.md)
- [The routes of Rails](/spec/27e-ruby-rails-later.md)
- [Pages and routes of frameworks](/spec/22c-website-api-pages.md)
