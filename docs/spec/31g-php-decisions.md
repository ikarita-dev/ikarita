---
type: Spec
title: "ikarita spec 31g — the PHP reader: the proposed decisions, the open questions, out of scope and the sources"
description: "The proposed decision rows D552 to D586 of the PHP reader, the five open questions for the owner in plain words with a recommendation for each, what stays out of all three releases and which platforms are not covered, the pages of the official documentation that each rule comes from with their versions, and what the author did not verify. The last of seven files on the PHP reader; a draft."
tags: [ikarita, spec, php, issue-9]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-23T21:36:13+09:00" }
---

This file is the last of seven files on the PHP reader (issue 9).

# Open questions for the owner

Each question can be answered with "yes" or with the other choice.

1. **May ikarita look into `.env.example` to learn which database an app
   uses?** Many Laravel and Symfony apps write "MySQL" or "PostgreSQL" only
   in this example file. ikarita would take one word (the name of the
   database) and never a password or an address. It would never open the
   real `.env` file.
   *Recommendation: yes.* Without it, many Symfony maps show no database.
2. **When the code only gives a default database, may the map show it?**
   A new Laravel app says "SQLite, unless the server says something else".
   The map would show SQLite and add a note that the server can choose
   another one. The other choice is to show no database in this case.
   *Recommendation: yes, with the note.* The app has a database, and a map
   without it is more wrong than a map with the default.
3. **Do the views (the HTML templates) stay a list on the card of the
   controller, and not boxes on the map?** Rails already works this way. A
   real app has hundreds of views.
   *Recommendation: yes, a list.* If you want a box for the views folder,
   it must come for Rails and PHP together, in a release of its own.
4. **Does a comment that only repeats the name count as "no
   description"?** Tools write comments such as `Class Order` above
   `Order`. If it does not count, more parts show "no description", and
   the check in CI asks for a true sentence when somebody changes the file.
   *Recommendation: it does not count as a description.* It tells the
   reader nothing.
5. **Do WordPress plugins and themes get a small support in release C?**
   The map would show their box, files, functions and services. It would
   not show the hooks, which are how WordPress code really works, and it
   would say so.
   *Recommendation: yes, but as the last piece.* If release C becomes too
   large, it moves to its own release D.

# The proposed decisions

These rows are proposals. They go to [decisions](/decisions.md) only when
the owner accepts them.

| # | Decision | Where |
| --- | --- | --- |
| D552 | **The PHP reader comes in three small releases:** A the structure, the class lines, the services and the descriptions; B routes, views and commands; C schedules, addresses, content, the calls of the JavaScript and WordPress. Each has all three frameworks. | 31a |
| D553 | **The Apps of PHP:** Laravel, Symfony and CakePHP by a package in `require` and a second sign; a Composer package; a PHP website or program, also with no `composer.json`. A manifest with only tools gives no box. | 31a |
| D554 | **In a monorepo each `composer.json` is an App,** and the root that keeps no file is none. | 31a |
| D555 | **The name and the description of a framework skeleton are not those of the app** (a fixed list). | 31a |
| D556 | **One box for the app and its JavaScript,** as D423. `vite`, `vp`, `mix` and `encore` are build commands; `resources/js` and `assets` are `browser code`. It also holds for Rails with Vite. | 31a |
| D557 | **The parser is `tree-sitter-php` 0.25.2** (MIT), in the parse child: 1.09 MB more in the binary. | 31a |
| D558 | **In a PHP file with an error, the facts outside the error nodes count;** the named argument `list:` is a known gap of the grammar and no error. | 31a |
| D559 | **The known folders have the words of their framework.** | 31b |
| D560 | **The kept files are those that `autoload` of `composer.json` names,** not a list for each framework. | 31b |
| D561 | **The static folder** is `public/`, `webroot/`, `extra.public-dir` or `web/`, without the files that a tool builds. | 31b |
| D562 | **The description of a PHP file is the PHPDoc block of its own class,** also with attributes between the two; `//` does not count. | 31b |
| D563 | **A PHPDoc text that only repeats the name is no description** (open question 4). | 31b |
| D564 | **One form for each template:** the PHPDoc block; an App: `description` of `composer.json`. | 31b |
| D565 | **A class name in PHP gives an exact line,** with the new fact `class-name`: the language and Composer define the one file. | 31c |
| D566 | **The order of the resolution:** the map of the App, the maps of the packages of the repository, then the one declaration. | 31c |
| D567 | **The names that CakePHP resolves** (tables, associations, components) give a dashed line, with the fact `constant`. | 31c |
| D568 | **A call of a function that one kept file declares gives a dashed line.** | 31c |
| D569 | **`require` with `__DIR__` is exact; with a plain path it is dashed.** | 31c |
| D570 | **Facades, container bindings and class names in configuration give no line of their own;** a general entry names them. | 31c |
| D571 | **No line to a base class of the app** (`Controller`, `AppController`, `AppView`, `AppHelper`), as D424. | 31c |
| D572 | **The new ecosystem `packagist`,** with the namespace as `lib`; an extension of PHP is a row; `aws/aws-sdk-php` has a variant for each service. | 31c |
| D573 | **One database engine for each app:** fixed text, extension, `.env.example` (question 1), then the default with an entry (question 2). | 31c |
| D574 | **The variables:** `env`, `getenv`, `$_ENV`, `%env(…)%`. A read in `config/` belongs to the App. | 31c |
| D575 | **`format` of the map data grows by 1** for the fact `class-name`. | 31d |
| D576 | **A route is an entry point of the file of its controller;** the path is as the framework writes it. | 31e |
| D577 | **A route with its code in the route file belongs to the App,** at the line of the route. | 31e |
| D578 | **A view is a page item of the controller that renders it,** no box and no line (question 3); also an Inertia page. | 31e |
| D579 | **A command is an entry point `cli` of its file.** | 31e |
| D580 | **A schedule of Laravel and Symfony with a fixed time, in its place of the framework, is a job.** CakePHP has none, and the map says it. | 31f |
| D581 | **A queue and an event are no job;** the lines to the message or event class show the flow. | 31f |
| D582 | **The address rule gets the PHP forms** (Guzzle, the clients of the three frameworks, curl). | 31f |
| D583 | **The content reads get the PHP forms;** `storage/`, `var/` and `tmp/` are no content. | 31f |
| D584 | **The three frameworks are servers of the JavaScript in their box;** `importmap.php` is read as data. | 31f |
| D585 | **WordPress plugins and themes are Apps in release C,** without hooks (question 5). | 31f |
| D586 | **The YAML subset and the plural rules of the Ruby reader move to one shared place** (the crate `ikarita-jsonc`, the crate for data files of the readers) before release B. No second copy, and no second new crate. | 31e |

D587 to D589 stay free for the answers of the owner.

# Out of scope of all three releases

- **Other platforms.** Covered: Laravel, Symfony, CakePHP 4 and 5,
  Composer packages, plain PHP; WordPress in part. CakePHP 3 gets its
  classes and its `.ctp` views. **Not covered:** Drupal (`.module` files
  and hooks), Magento, Joomla, TYPO3, Yii, CodeIgniter, Laminas and
  CakePHP 2. They get the rules of a package or of plain PHP: box, files,
  class lines, services. No routes and no words of their own. The release
  text names them.
- The content of Blade, Twig and PHP templates; Livewire and Blade tags.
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
| Inertia; WordPress | `inertiajs.com/routing`; `developer.wordpress.org` (plugin header, main stylesheet) |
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
