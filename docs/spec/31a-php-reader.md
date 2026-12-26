---
type: Spec
title: "ikarita spec 31a — the PHP reader: releases, files, Apps, words, parser and limits"
description: "How the PHP reader of issue 9 finds its files and its Apps (a Laravel app, a Symfony app, a CakePHP app, a Composer package, a PHP website or program), gives their label, word, outputs and tags, which files it reads as data (composer.json and the configuration of the frameworks), how the JavaScript of such an app goes into its box, the parser tree-sitter-php with its measures, the limits and the speed. The first of seven files on the PHP reader. The owner accepted the plan on 2026-12-23; release A is built."
tags: [ikarita, spec, php, issue-9]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-24T02:34:37+09:00" }
---

This file is the first of seven files on the PHP reader (issue 9). The
owner accepted the plan on 2026-12-23. Release A is built, for
`0.1.0-alpha.20`; releases B and C come after it. The rows D552 to D586 are in 31g, each
with its mark: what the owner confirmed and what the lead proposes.

| File | What it specifies | Release |
| --- | --- | --- |
| `31a` (this file) | The releases, the files, the Apps, the word, the outputs, the tags, the parser, the limits, the speed | A |
| [31b](/spec/31b-php-inside.md) | Folders and files, what is left out, the static folder, the descriptions, the hash of the code | A |
| [31c](/spec/31c-php-relations.md) | Class names, `require`, packages of the repository, services, the database engine, variables | A |
| [31d](/spec/31d-php-examples.md) | The examples, the tests, the order of work, the size, the speed, the risks | A |
| [31e](/spec/31e-php-routes-views.md) | Routes, views, commands | B |
| [31f](/spec/31f-php-jobs-addresses.md) | Jobs, addresses, content folders, calls of the JavaScript | C |
| [31g](/spec/31g-php-decisions.md) | The decisions, out of scope, the sources | all |

**The goal.** A person opens the map of a Laravel, Symfony or CakePHP app
and recognises it: the app, its models, controllers and services, which
file uses which, the database and Stripe, and what breaks when a model
changes. Today a `.php` file is only counted in `Languages that the map
cannot read` (D230).

# The releases

Three small releases (D552). Each one is useful alone. Python (issue 10)
comes after them.

| Release | What the person gets | Questions of the brief |
| --- | --- | --- |
| **A**, `0.1.0-alpha.20` | One box for each app. Its folders and files with the words of the framework. The description of each part. A line for each class that a file names, so also from a controller to its model, from a model to its relations and from a listener to its event. The services, the database engine, the static folder, and the JavaScript of the app inside its box. | 1, 2, 3, 4 |
| **B**, `0.1.0-alpha.21` | What a user can reach: each route (`GET /orders/{id}`) on the controller that answers it, each view that a controller renders, each command. | 2, 4 |
| **C**, `0.1.0-alpha.22` | What runs with no user (the declared schedules), the services that the code reaches by an address, the content folders with `shown at`, and the line from the JavaScript to the route. | 1, 2, 4 |

**Why A is useful alone.** The Ruby reader needed its constant rule in
release A, because a Rails app has almost no `require` (D403). PHP is the
same case with a better answer: the name of a class gives its file by a
rule of the language and of Composer (31c). In the four public apps of the
measure below, that rule alone gives thousands of lines.

**All three frameworks are in each release** (the owner, 2026-12-18). A
release with only one framework would share almost all of its code with
the other two, because the class rule, the parts and the descriptions do
not depend on the framework.

# Rules for the whole reader

- The reader identifier is `php`. It comes after `ruby` in the reader order.
- It reads only the files of the list of the core (03a). It runs no
  command: no `php`, `composer`, `artisan`, `bin/console` or `bin/cake`
  (D59). **It never runs code of the repository.** A configuration file
  in PHP is code: the reader reads only its literal forms from the tree.
- It never opens `.env`, `.env.local` or another `.env` file, except
  `.env.example`, from which it takes only the name of the database engine
  (31c, D573). It never reads `composer.lock`, `auth.json` or
  `config/app_local.php`.
- **The code files** are the files with the extension `php`, in
  lowercase, and the files that `bin` of a `composer.json` names. **A
  template is no code file:** `*.blade.php`, `*.phtml`, `*.ctp`, `*.twig`,
  and each `.php` file in a view folder (31b).
- The core removes `PHP` from its table of languages that no reader reads.
- The reader is a new crate, `ikarita-reader-php`. It needs a first
  publish by hand (16b, "A new crate").

**Recognising files** (03a): the list has a `composer.json` or a code file
`*.php`, outside a skipped path.

# The files that the reader reads as data

| File | What the reader takes | Release |
| --- | --- | --- |
| `composer.json` | `name`, `description`, `type`, `bin`; the package names and versions of `require` and `require-dev`; `autoload` (`psr-4`, `psr-0`, `classmap`, `files`, `exclude-from-classmap`); `extra.public-dir` | A |
| `config/database.php` (Laravel), `config/packages/doctrine.yaml` (Symfony), `config/app.php` (CakePHP) | the engine of the database (31c) | A |
| each `.php` file of `config/`; the `.yaml` files of `config/` of a Symfony app | the names of environment variables (31c) | A |
| `.env.example` | one word: the name of the database engine (31c) | A |
| the route files | the routes (31e) | B |
| `routes/console.php`, `bootstrap/app.php`, `app/Console/Kernel.php` (Laravel) | the schedules (31f) | C |

- `composer.json` is JSON: the reader uses the parser of `ikarita-jsonc`.
- **A `composer.json` that cannot be read** does not stop the tool (as
  D228): its folder gives no App by its manifest, and the map gets the
  entry `composer.json files that cannot be read`, with the place.

# The Apps

An App is a unit that runs or is built (D204). A folder has at most one
PHP App. A code file belongs to the PHP App with the deepest App folder
that contains it (D553).

The reader finds the Apps in this order. Each step sees only the folders
that the steps before did not take. "Names X" means that `require` has X;
`require-dev` does not count.

1. **A Laravel app:** the `composer.json` names `laravel/framework`, and
   the folder has the file `artisan` or `bootstrap/app.php`.
2. **A Symfony app:** it names `symfony/framework-bundle` or
   `symfony/symfony`, and the folder has `bin/console`,
   `config/bundles.php`, `src/Kernel.php` or `app/AppKernel.php`.
3. **A CakePHP app:** it names `cakephp/cakephp`, and the folder has
   `src/Application.php`, `bin/cake.php` or `webroot/index.php`.
4. **A package:** a `composer.json` whose `type` is not `project`, with
   an `autoload` or a `bin` that keeps at least one code file. Composer
   says that a `composer.json` with no `type` is a `library`. A folder of
   this step that holds `index.php`, or a static folder (31b) with
   `index.php`, is no package: it goes to step 5.
5. **A PHP website or program:** each other `composer.json` that keeps at
   least one code file; or, **with no `composer.json` at or above it**,
   the highest folder that holds `index.php`, or that holds `public/`,
   `web/`, `webroot/`, `htdocs/` or `www/` with `index.php`.

- A second sign is needed in steps 1 to 3, because a package can name the
  framework (`laravel/framework` for its tests or its service provider).
- **A `composer.json` with only tools gives no box:** no `autoload`, or an
  `autoload` that keeps no file (PHPStan in `tools/`, Deployer beside a
  Go app). So does a `composer.json` in a folder named `template`,
  `templates`, `stubs`, `skeleton`, `tests`, `fixtures` or `examples`.
- **A monorepo** (D554). Each `packages/<x>/composer.json` is an App of
  its own. The root `composer.json` often maps the same folders in its
  `autoload`; each file still goes to the deepest App. A root that keeps
  no file of its own is no App. A CakePHP plugin or a Laravel module with
  no `composer.json` stays a folder of its app.
- **A code file of no App** is loose: the entry `PHP files outside a
  composer.json and a website` for each folder of the root that holds
  one, at its first file. A file that 31b leaves out does not count.

| Field | Value |
| --- | --- |
| kind | `php-app` |
| role | `app` |
| stable name | `php-app:<App folder>`: `php-app:.`, `php-app:packages/forms` |
| label | a package: its full `name` (`acme/invoices`), as a PHP developer writes it. Steps 1 to 3 and 5: the text after `/` in `name`, except a name of a skeleton (below); else the name of the App folder, `.` for the root (D426, D427) |
| parent | none |
| `code` | `composer.json`; with none, the `index.php`; line null |
| `folder` | the App folder |
| `ownFiles` | `composer.json`, `composer.lock`, `artisan`, `symfony.lock`, `bin/console`, `bin/cake*`, and each file of `config/`, `routes/` and `bootstrap/` |

**The texts of a skeleton are not the app** (D555). `composer
create-project` copies a `composer.json`, and many apps never change it.
A fixed list holds these names and descriptions; an equal text gives no
label and no description:

| Skeleton | `name` | `description` |
| --- | --- | --- |
| Laravel | `laravel/laravel` | `The skeleton application for the Laravel framework.`, `The Laravel Framework.` |
| Symfony | `symfony/skeleton`, `symfony/website-skeleton` | `A minimal Symfony project recommended to create bare bones applications` |
| CakePHP | `cakephp/app` | `CakePHP skeleton app` |
| Slim | `slim/slim-skeleton` | `A Slim Framework skeleton application for rapid development` |

# One box for the app and its JavaScript

All that is in the folder of an App of steps 1 to 3, or of a PHP website, is
inside its box (D556, D604; the rule of D423 for Rails). The PHP reader
gives these Apps in `hosts`; the JavaScript reader gives in `joins` each App
that only builds the code of its host; the core puts it inside. The
JavaScript reader finds the host by its files (`host.rs`): a
`composer.json` beside `artisan`, `bin/console`, `bin/cake.php` or another
sign of step 1 to 3, an `index.php` in the folder or in its served folder,
or `config/application.rb` of Rails.

- **In or below the folder of a host**, `vite`, `vp`, `mix`, `encore` and
  `webpack-cli` are build commands, and a `vite.config.js` is no sign of a
  website. This also holds for Rails with Vite. With no host nothing
  changes.
- **In the folder of a PHP app itself**, a `package.json` joins unless it
  has a sign of its own (D604): an `index.html`, a `main`, `exports` or
  `bin`, a framework such as Next.js, a Wrangler file, another package that
  names it, or a script that starts a code file (`node chat/server.js`). A
  script in `build/` or with the name of a build tool
  (`node dev/build/esbuild.mjs`) starts nothing. A package with only
  `devDependencies` is an App too, as in each new Laravel app.
- **The folder with the word `browser code`** of a PHP app is the first of
  `resources/js`, `resources/ts`, `resources/assets/js`, `assets` and
  `webroot/js`.
- **An `importmap.php` with no package** (Symfony AssetMapper) gives the
  folder `assets`, as `config/importmap.rb` of Rails gives
  `app/javascript`.
- **A page in the served folder of a PHP app is no website of its own**
  (D605): `public/libs/picker/index.html` belongs to a copied library. A
  website in another folder (`site/index.html`) stays an App.
- The static folder takes the place of `js-folder:public` (28a), so the
  code files in it are inside the static folder.

Vue, React and Svelte files of an Inertia app are thus in the box of the
Laravel app, with the lines between them (19c, 25a). A package that starts
its own program in the App folder is a part inside the App (D440).

# The word, the outputs and the tags

The first row that is true gives the word (D32, D204).

| Sign | Word | Output |
| --- | --- | --- |
| step 1 | `Laravel app` | `website` |
| step 2 | `Symfony app` | `website` |
| step 3 | `CakePHP app` | `website` |
| step 4, `type` is `symfony-bundle` | `Symfony bundle` | `library` |
| step 4, `type` is `cakephp-plugin` | `CakePHP plugin` | `library` |
| step 4, with `bin` | `command-line program` | `binary` |
| step 4 | `Composer package` | `library` |
| step 5, names `slim/slim` | `Slim app` | `website` |
| step 5, with `index.php` in it or in its static folder | `PHP website` | `website` |
| step 5 | `PHP program` | `binary` |

**The tags** are the names of this fixed list that `require` has, as
written: `laravel/framework`, `livewire/livewire`,
`inertiajs/inertia-laravel`, `filament/filament`, `laravel/horizon`,
`laravel/octane`, `laravel/sanctum`, `laravel/passport`, `laravel/mcp`,
`symfony/framework-bundle`, `symfony/messenger`, `symfony/scheduler`,
`api-platform/core`, `easycorp/easyadmin-bundle`, `twig/twig`,
`doctrine/orm`, `cakephp/cakephp`, `cakephp/authentication`,
`cakephp/queue`, `slim/slim`.

# The parser

The reader parses with `tree-sitter` 0.26 (D208) and one more grammar
(D557). Checked on crates.io on 2026-12-23:

| Crate | Version | Licence | Its need |
| --- | --- | --- | --- |
| `tree-sitter-php` | 0.25.2 (2026-11-19) | MIT | `tree-sitter-language` 0.1; `cc` 1.2 to build; no `rust-version` |

**Measured** in a small crate outside the repository, on macOS arm64, with
the versions of `Cargo.lock` and the release profile of ikarita:

| Measure | Result |
| --- | --- |
| Build with Rust 1.89.0 | passes |
| C code in the crate | two parsers, 7.6 MB (`php`) and 7.2 MB (`php_only`), and a scanner. The reader uses only `LANGUAGE_PHP`, which also reads HTML around `<?php` |
| Growth of the binary | **1.09 MB** (2 552 672 to 3 643 648 bytes), against 2.6 MB for Ruby |
| Parse speed | 6 133 files (29.5 MB) of five public repositories in 1.8 to 1.9 s: about 16 MB in each second, 0.3 ms for a file |
| Files with an error | 13 of 6 133, and 4 of 13 006 in five more repositories |
| New syntax | attributes, enums, property hooks, `private(set)`, the pipe operator, `new X()->y()`, `clone($x, […])`: no error. The cast `(void)` of PHP 8.5: an error |

**One known gap, `list:`** (D558). 16 of the 17 files with an error have the
same cause: the grammar refuses the named argument `list:` (`f(list:
$rows)`), which PHP 8 accepts. The error node holds only the text `list:`
inside the arguments. The reader ignores an error node of exactly this
form, so the file is not "read in part". The build worker reports the gap
to the grammar.

## A file with an error

The file stays a part (D229). **The facts of the whole tree count, except
those in an error node** (D558). This is wider than the rule of Ruby and
JavaScript (the nodes before the first error). Reason: tree-sitter puts an
error of PHP inside one statement, and the rest of the class stays
correct. When the error node holds a class or a function, or is a child of the
program or of the body of a class, the old rule applies: no fact after it. Each such file gives the entry `PHP files that the
map reads only in part`.

# The limits

The limits of 27a apply, with PHP words: 4 MiB and 500 000 tokens for a
code file, 60 seconds for a file in the parse child, 10 000 references for
a file, 20 000 kept code files. A `composer.json` has the limit of a
`package.json` (19a). The reader parses in **the parse child** (03e, D229;
ticket 22), with the argument `php`: up to 64 files and 250 000 bytes in a
request (D490). It walks the tree with a cursor and keeps the kinds of the
parents in a stack (27d). A file that is not UTF-8 gives no fact.

# The speed

The goal (D318): 1 000 code files of 5 KB in at most 1 second for the
whole command `ikarita map`. The parse takes about 0.3 s of it. The work
is linear: one parse for each file, and one lookup for each class name.

# The entries

| Text | One entry for |
| --- | --- |
| `PHP files outside a composer.json and a website` | each folder of the root with loose files: the first file |
| `PHP files that the map reads only in part` | each file, also a configuration file of an App |
| `PHP files with references over the limit of the map` | each file |
| `composer.json files that cannot be read` | each file |

The entries of the relations are in 31c, 31e and 31f.

# Sameness

The same tree gives the same facts (D69, D72). No fact depends on
`vendor/`, on `composer.lock`, on the PHP version or on the case rule of
the file system.

# Related

- [Inside an App](/spec/31b-php-inside.md), [the relations](/spec/31c-php-relations.md)
- [The decisions](/spec/31g-php-decisions.md)
- [The Ruby reader](/spec/27a-ruby-reader.md), the pattern of this reader
- [The parse child](/spec/03e-command-runner.md)
