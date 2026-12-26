---
type: Spec
title: "ikarita spec 31g — the PHP reader: the decisions, out of scope and the sources"
description: "The decision rows D552 to D586 of the PHP reader, each with its mark (confirmed by the owner on 2026-12-23, or a proposal of the lead), what stays out of all three releases and which platforms are not covered, the pages of the official documentation that each rule comes from with their versions, and what the author did not verify. The last of seven files on the PHP reader."
tags: [ikarita, spec, php, issue-9]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-27T01:27:19+09:00" }
---

This file is the last of seven files on the PHP reader (issue 9).

# The decisions

The rows that are built are in [decisions](/decisions.md), with D597 and the
next rows of the build; that file wins. The owner accepted the plan on 2026-12-23. **Owner** marks a row that the
owner confirmed. **Lead** marks a detail that the lead proposes and that
the owner did not confirm one by one. The rows go to
[decisions](/decisions.md), with the same numbers and marks, when the build
of their release starts.

Releases A, B and C are built. The rows that the build added are D597
to D608 (release A) D650 to D655
(release B) and D656 to D659 (release C).

There is no open question.

| # | Decision | Where | Mark |
| --- | --- | --- | --- |
| D552 | **The PHP reader comes in three small releases:** A = `0.1.0-alpha.20`, the structure, the class lines, the services and the descriptions; B = `0.1.0-alpha.21`, routes, views and commands; C = `0.1.0-alpha.22`, schedules, addresses, content and the calls of the JavaScript. Each has all three frameworks. The build starts when `0.1.0-alpha.19` is merged. Python comes after C. | 31a | Owner |
| D553 | **The Apps of PHP:** Laravel, Symfony and CakePHP by a package in `require` and a second sign; a Composer package; a PHP website or program, also with no `composer.json`. A manifest with only tools gives no box. | 31a | Lead |
| D554 | **In a monorepo each `composer.json` is an App,** and the root that keeps no file is none. | 31a | Lead |
| D555 | **The name and the description of a framework skeleton are not those of the app** (a fixed list). | 31a | Lead |
| D556 | **One box for the app and its JavaScript,** as D423. `vite`, `vp`, `mix` and `encore` are build commands; `resources/js` and `assets` are `browser code`. It also holds for Rails with Vite. | 31a | Lead |
| D557 | **The parser is `tree-sitter-php` 0.25.2** (MIT), in the parse child: 1.09 MB more in the binary. | 31a | Lead |
| D558 | **In a PHP file with an error, the facts outside the error nodes count;** the named argument `list:` is a known gap of the grammar and no error. | 31a | Lead |
| D559 | **The known folders have the words of their framework.** | 31b | Lead |
| D560 | **The kept files are those that `autoload` of `composer.json` names,** not a list for each framework. | 31b | Lead |
| D561 | **The static folder** is `public/`, `webroot/`, `extra.public-dir` or `web/`, without the files that a tool builds. | 31b | Lead |
| D562 | **The description of a PHP file is the PHPDoc block of its own class,** also with attributes between the two; `//` does not count. | 31b | Lead |
| D563 | **A PHPDoc text that only repeats the name of the class is no description.** The rule only decides if an existing comment counts. | 31b | Owner |
| D564 | **PHP has no rule of its own for writing a description:** `ikarita describe` writes it, as for each language. The hash of the code leaves out the comment nodes of the tree and keeps attributes, `declare` and HTML; a template and a file with an error use all their bytes. | 31b | Lead |
| D565 | **A class name in PHP gives an exact line,** with the new fact `class-name`: the language and Composer define the one file. | 31c | Lead |
| D566 | **The order of the resolution:** the map of the App, the maps of the packages of the repository, then the one declaration. | 31c | Lead |
| D567 | **The names that CakePHP resolves** (tables, associations, components) give a dashed line, with the fact `constant`. | 31c | Lead |
| D568 | **A call of a function that one kept file declares gives a dashed line.** | 31c | Lead |
| D569 | **`require` with `__DIR__` is exact; with a plain path it is dashed.** | 31c | Lead |
| D570 | **Facades, container bindings and class names in configuration give no line of their own;** a general entry names them. | 31c | Lead |
| D571 | **No line to a base class of the app** (`Controller`, `AppController`, `AppView`, `AppHelper`), as D424. | 31c | Lead |
| D572 | **The new ecosystem `packagist`,** with the namespace as `lib`; an extension of PHP is a row; `aws/aws-sdk-php` has a variant for each service. | 31c | Lead |
| D573 | **One database engine for each app:** fixed text, extension, `.env.example`, then the default. The reader takes only the name of the engine from `.env.example` and never opens `.env`. A default shows with a note. | 31c | Owner (`.env.example`, never `.env`, and the default with a note); Lead (the order of the steps, the fact `default-of`) |
| D574 | **The variables:** `env`, `getenv`, `$_ENV`, `%env(…)%`. A read in `config/` belongs to the App. | 31c | Lead |
| D575 | **The map data gets the next `format` and the snapshot the next version** after those of `0.1.0-alpha.19`, for the facts `class-name` and `default-of`. | 31d | Lead |
| D576 | **A route is an entry point of the file of its controller;** the path is as the framework writes it. | 31e | Lead |
| D577 | **A route with its code in the route file belongs to the App,** at the line of the route. | 31e | Lead |
| D578 | **A view is a page item on the card of the controller that renders it,** no box and no line; also an Inertia page. | 31e | Owner (a list, no boxes); Lead (the Inertia page) |
| D579 | **A command is an entry point `cli` of its file.** | 31e | Lead |
| D580 | **A schedule of Laravel and Symfony with a fixed time, in its place of the framework, is a job.** CakePHP has none, and the map says it. | 31f | Lead |
| D581 | **A queue and an event are no job;** the lines to the message or event class show the flow. | 31f | Lead |
| D582 | **The address rule gets the PHP forms** (Guzzle, the clients of the three frameworks, curl). | 31f | Lead |
| D583 | **The content reads get the PHP forms;** `storage/`, `var/` and `tmp/` are no content. | 31f | Lead |
| D584 | **The three frameworks are servers of the JavaScript in their box;** `importmap.php` is read as data. | 31f | Lead |
| D585 | **WordPress is out of the plan.** Without its hooks the map shows boxes but not how they work together. The rules of plain PHP still apply. | 31g | Owner |
| D586 | **The YAML subset and the plural rules of the Ruby reader move to one shared place** (the crate `ikarita-jsonc`, the crate for data files of the readers) before release B. No second copy, and no second new crate. | 31e | Lead |

D587 to D589 stay free for the build.

# Out of scope of all three releases

## Out of scope, later: WordPress (D585)

The owner took WordPress out of the plan on 2026-12-23.

**The reason.** WordPress code works together through hooks: one file says
`add_action('init', 'shop_start')`, and another file starts the hook by its
name. Without the hooks the map shows boxes, but not how they work together.
That does not answer question 4 of the brief. A later design must start with
the hooks.

**What the map gives today** for such a repository, by the rules of plain
PHP (31a to 31c):

| Repository | The map |
| --- | --- |
| A theme, or a plugin with an `index.php` | a `PHP website` |
| A plugin with a `composer.json` that loads its code | a `Composer package` |
| Another plugin | no box: the entry `PHP files outside a composer.json and a website` |
| A complete WordPress website | one `PHP website`; WordPress itself (`wp-admin`, `wp-includes`, `wp-*.php`) is third-party code and left out |

A box has its folders and files, the solid lines of class names and of
`require __DIR__`, the dashed lines of function calls, the packages and the
descriptions. It has **no** hooks, shortcodes, blocks, REST routes,
templates of a theme and no database. The entry `classes and functions that
a service container, a facade, a hook or a name in a string gives` says it
on the map. The release text says that WordPress is not covered.

## The rest

- **Other platforms.** Covered: Laravel, Symfony, CakePHP 4 and 5,
  Composer packages and plain PHP. CakePHP 3 gets its
  classes and its `.ctp` views. **Not covered:** Drupal (`.module` files
  and hooks), Magento, Joomla, TYPO3, Yii, CodeIgniter, Laminas and
  CakePHP 2. They get the rules of a package or of plain PHP: box, files,
  class lines, services. No routes and no words of their own. The release
  text names them.
- The content of Blade, Twig and PHP templates, but for the names that
  [33b](/spec/33b-request-map-work.md) follows: other templates, files for the browser and
  the components of Livewire.
- The class that the container gives for an interface; the type of a
  variable; magic methods; `class_alias`; a class name in a string or in
  a PHPDoc block.
- SQL tables, migrations and queries (D45).
- MCP tools of `laravel/mcp`, GraphQL schemas, broadcasting channels,
  middleware groups, policies as rules: later, on request.
- The admin pages that Filament, Nova or EasyAdmin make.
- A check with PHPStan or another tool: ikarita runs no PHP (D59).

# The sources

Read on 2026-12-23. The version is the one that the page shows.

| Rule | Page |
| --- | --- |
| The autoload map, `type`, `bin`, `require` | Composer, `getcomposer.org/doc/04-schema.md`; PSR-4, `php-fig.org/psr/psr-4` |
| The full name of a class | PHP manual, `language.namespaces.rules` |
| The path of `include`; the doc comment | PHP manual, `function.include`, `reflectionclass.getdoccomment` |
| Laravel **13.x**: folders, routes, resources, views, engine, `env`, schedules, commands, events, facades, container, Vite | `laravel.com/docs/13.x/`: `structure`, `routing`, `controllers`, `views`, `blade`, `database`, `configuration`, `scheduling`, `artisan`, `events`, `facades`, `container`, `vite`; `docs/12.x` has the same folders, and all its route methods except `query` |
| Symfony **8.2**: folders, routes, templates, Doctrine, schedules, messages, assets, commands | `symfony.com/doc/current/`: `best_practices`, `configuration/override_dir_structure`, `routing`, `templates`, `doctrine`, `doctrine/associations`, `scheduler`, `messenger`, `frontend/asset_mapper`, `console`, `http_client` |
| CakePHP **5.x**: folders, names, routes, tables, views, engine, plugins, cron | `book.cakephp.org/5.x/`: `intro/conventions`, `development/routing`, `orm/table-objects`, `orm/associations`, `orm/database-basics`, `views`, `controllers`, `plugins`, `console-commands/cron-jobs`; the default table: `src/Controller/Controller.php` of `cakephp/cakephp` |
| The text of `bin/cake bake`; the skeletons | `cakephp/bake` (branch 3.x), `laravel/laravel`, `cakephp/app`, `symfony/skeleton` on GitHub |
| Inertia | `inertiajs.com/routing` |
| The grammar; the packages | `crates.io`, `packagist.org` |

The measures of 31a to 31e come from shallow clones of public
repositories: two Laravel apps, the Symfony demo, a Symfony 5.4 app, a
CakePHP 5 app, Monolog, the skeletons, Filament and WordPress. The counts
of lines are a scan with regular expressions, not the reader: they show
the size, not the exact number.

# Not verified

- The rules for versions before Laravel 11, Symfony 6.4 and CakePHP 4 come
  from general knowledge, not from their old manuals: the
  `RouteServiceProvider`, the `Console/Kernel.php`, `web/`,
  `src/Template/*.ctp`, `Annotation\Route`, the old text `The Laravel
  Framework.`. The build worker checks each one on an old tag.
- The folder names `app/Livewire`, `src/Message`, `src/MessageHandler` and
  `src/EventListener`, and the `Pages` folder of Inertia, are conventions
  of the examples in the documentation; the author did not find a rule.
- The parse speed has no idle computer: other work ran at the same time.
  The best of several runs is in 31a, and a loaded run took up to 5 s.
- The binary was measured in a small program, not in ikarita.
- The growth from the code of the reader is an estimate.
- No route table was compared with a framework: that is a test of
  release B.

# Related

- [The PHP reader](/spec/31a-php-reader.md)
- [Decisions](/decisions.md)
- [The catalog](/spec/21b-catalog.md)
