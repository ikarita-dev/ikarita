---
type: Spec
title: "ikarita spec 31b — the PHP reader: the parts inside an App and their descriptions"
description: "How the PHP reader makes the folder and file parts of a PHP App, the words of the known folders of Laravel, Symfony and CakePHP, what it keeps (the folders that Composer loads) and what it leaves out (tests, migrations, views, configuration, generated code, vendor), the static folder, where a description comes from (the PHPDoc block above the class, but not a block that only repeats the name), and how the hash of the code of a PHP part leaves out the comments. The second of seven files on the PHP reader; the owner accepted the plan on 2026-12-23."
tags: [ikarita, spec, php, issue-9]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-31T21:25:43+09:00" }
---

This file is the second of seven files on the PHP reader (release A).
[31a](/spec/31a-php-reader.md) gives the words "App", "App folder" and
"code file".

# Folders and files

Each kept code file is a part. Each folder between the App folder and a
kept file is a part (D205, D222).

| Field | Folder | File |
| --- | --- | --- |
| kind | `php-folder` | `php-file` |
| role | `inside` | `inside` |
| word | `folder`, or the word of a known folder (below) | `PHP file` |
| stable name | `php-folder:<path>` | `php-file:<path>` |
| label | the name of the folder | the name of the file, with `.php` |
| parent | the folder that contains it, else the App | the same |
| `code` | its first kept file in byte order; line null | the file, line null |

- **A class, an interface, a trait and an enum are no parts of their
  own.** PSR-4 puts one class in one file: in the public apps of the
  measure (31a), no file of `app/` or `src/` declares two. The file is the
  part.
- The reader joins no folder with another (D222). A folder with no kept
  code file in it is no part.

**The known folders** (D559). In an App of the framework, these folders,
from the App folder, have a word of their own in place of `folder`. The
word says the kind of the folder, never what it does (D52). The names are
those of the documentation of each framework (31g, "The sources").

| Laravel | Word | Symfony | Word | CakePHP | Word |
| --- | --- | --- | --- | --- | --- |
| `app/Models` | `Eloquent models` | `src/Entity` | `Doctrine entities` | `src/Model/Table` | `CakePHP tables` |
| `app/Http/Controllers` | `Laravel controllers` | `src/Controller` | `Symfony controllers` | `src/Model/Entity` | `CakePHP entities` |
| `app/Http/Middleware` | `Laravel middleware` | `src/Repository` | `Doctrine repositories` | `src/Model/Behavior` | `CakePHP behaviors` |
| `app/Http/Requests` | `form requests` | `src/Form` | `Symfony forms` | `src/Controller` | `CakePHP controllers` |
| `app/Jobs` | `queued jobs` | `src/Command` | `Symfony commands` | `src/Controller/Component` | `CakePHP components` |
| `app/Events` | `Laravel events` | `src/EventSubscriber`, `src/EventListener` | `event listeners` | `src/Command` | `CakePHP commands` |
| `app/Listeners` | `event listeners` | `src/Message` | `Messenger messages` | `src/Mailer` | `CakePHP mailers` |
| `app/Mail` | `Laravel mails` | `src/MessageHandler` | `message handlers` | `src/Middleware` | `CakePHP middleware` |
| `app/Notifications` | `Laravel notifications` | `src/Security` | `Symfony security` | `src/Form` | `CakePHP forms` |
| `app/Policies` | `Laravel policies` | `src/Twig` | `Twig extensions` | `src/View/Helper` | `view helpers` |
| `app/Providers` | `service providers` | | | `src/View/Cell` | `view cells` |
| `app/Console/Commands` | `Artisan commands` | | | `plugins` | `CakePHP plugins` |
| `app/View/Components` | `Blade components` | | | | |
| `app/Livewire`, `app/Http/Livewire` | `Livewire components` | | | | |

A folder with the word `queued jobs` holds code files. It is not a job of
the map (role `job`): that needs a declared schedule (31f, D206).

# What the reader keeps

**Composer says which folders are the code of the app** (D560). This is a
better sign than a fixed list for each framework: a Laravel app can put
its code in `src/` or `modules/`, and its `composer.json` says it.

| App | Kept |
| --- | --- |
| `Laravel app`, `Symfony app`, `CakePHP app`, a package, `Slim app` | each code file in a folder or file of `autoload` (`psr-4`, `psr-0`, `classmap` without `exclude-from-classmap`, `files`), and each file of `bin` of the `composer.json`. `autoload-dev` does not count |
| `PHP website`, `PHP program` | each code file of the App folder |

- **A file comes back** when a kept file reaches it with a `require` that
  finds it (31c), also through other such files, unless it is a test.
- An App with no `autoload` and a framework (rare) uses the folder of the
  framework: `app/` or `src/`.
- `src/Kernel.php` and `src/Application.php` are kept: the app names them.

# What is left out

A left-out file is no box and gives no relation. The quiet line counts
each reason (D203). Folder names compare in lowercase, at any depth below
the App folder, except where the table says "directly" (in the App folder).

| Reason | Folders and files |
| --- | --- |
| third-party code | `vendor`, `node_modules`, a name that starts with `.` (03a); `wp-admin`, `wp-includes` and the files `wp-*.php` beside them (WordPress itself) |
| tests | `test`, `tests`, `spec`, `fixtures`, `datafixtures`, `testdata` |
| examples | `example`, `examples`, `sample`, `samples` |
| scripts | `database/migrations`, `database/seeders`, `database/seeds`, `database/factories`; `migrations`, `src/Migrations`, `config/Migrations`, `config/Seeds`; `bin` and `scripts`, directly, except the files of `bin` of the `composer.json` |
| configuration (in a CakePHP app and a Laravel app the folder of the settings and the routes are parts, 33a) | `config`, `routes`, `bootstrap`, `lang`, `translations`, directly; `.php-cs-fixer*.php`, `rector.php`, `ecs.php`, `deploy.php`; `public/index.php` and `webroot/index.php` of steps 1 to 3 |
| generated | `stubs`; `_ide_helper*.php`, `.phpstorm.meta.php`; one of the first 5 lines holds `@generated`, `DO NOT EDIT` or `Do not edit` |
| built | `var`, `tmp`, `logs`, `storage`, `bootstrap/cache`, directly |

- **`Factories` counts only in `database/`.** In PHP a folder
  `app/Factories` is code of the app (the pattern "factory"), unlike the
  test factories of Ruby (27b).
- **A name such as `LabTest.php` is not a sign of a test.** The folder
  is. A model of a laboratory test must stay on the map. For the same
  reason, only `tests`, `fixtures`, `datafixtures` and `testdata` count
  inside the folders that Composer loads; `test`, `spec`, `example` and
  `sample` count outside them (D599).
- **`config/` inside a kept folder stays:** a Laravel app can hold
  `app/Config/`.
- **Views** (`resources/views`, `templates`, `src/Template`, `views`, and
  the `templates` of each CakePHP plugin) hold templates, not code files.
  They give no count. In a CakePHP app and a Laravel app each folder of
  templates is a part (33a, D744), and a view is a file of its folder. In the
  other apps they are files of the deepest part that contains them, as the
  `.erb` files of Rails (27b). A plain PHP website
  has no view folder: its pages reach a template with `require`, so the
  template is a code file (D600). They become items of
  the controllers in release B (31e).

# The static folder

The rules of 28a apply (D561). The static folder takes its place inside
the App, with `files`, `folders` and `served-at` = `/`.

| App | Static folder |
| --- | --- |
| `Laravel app` | `public/` |
| `Symfony app` | `extra.public-dir` of `composer.json`; else `public/`; else `web/` (before Symfony 4) |
| `CakePHP app` | `webroot/` |
| `Slim app`, `PHP website` | the first of `public/`, `web/`, `webroot/`, `htdocs/`, `www/` with an `index.php` |

- **Not counted in it:** the built files `public/build`, `public/bundles`,
  `public/assets` of a Symfony app, `public/storage`, `public/vendor`,
  `public/hot` and `public/mix-manifest.json`. A tool writes them.
- `index.php` of a `PHP website` is a kept code file. It is then inside
  the static folder part, as a script in `public/` of a JavaScript App.
- When the App folder itself is the web root (`index.php` directly in it),
  there is no static folder: its files are files of the App.
- The entry `a static folder that a configuration of the framework moves`
  (28a) covers `usePublicPath` of Laravel and `App.wwwRoot` of CakePHP.

# Descriptions

From `0.1.0-alpha.19` (29a to 29c), the text of a part comes first from
its entry in `docs/ikarita/descriptions/`, which `ikarita describe` writes
for each language in the same way. This section says only which **existing**
texts of the code the PHP reader gives. They count when the part has no
entry, and `ikarita describe --import` can copy them.

| Part | Text of the manifest | Doc comment |
| --- | --- | --- |
| App with a `composer.json` | its `description`, but not a text of a skeleton (31a, D555) | none |
| `PHP website` with no `composer.json` | none | the description of its `index.php` |
| folder | none | the description of the kept file `<Folder>.php` beside it (`Services/Billing.php` for `Services/Billing/`) |
| file | none | below |

**The description of a file** (D562). The **doc comment** of a declaration
is the last `/** … */` before it, as in `ReflectionClass::getDocComment`
of PHP. Between the two there can be only spaces, attributes (`#[…]`) and
the words `final`, `abstract` and `readonly`.

1. **The own declaration** is the class, interface, trait or enum with the
   name of the file (`Order` in `Order.php`). Its doc comment is the
   description.
2. Else, the doc comment of the first such declaration of the file.
3. Else, when the file declares none (`helpers.php`), the first
   `/** … */` of the file, before any code except `declare`, with an empty
   line, another block or nothing after it: else it is the block of the
   function below it.
4. The text is the comment without `/**`, `*/` and the `*` of each line.
   It stops at the first line that starts with `@`. `{@see X}` gives `X`.
5. **These texts are no description:** an empty text (a block with only
   `@property` or `@package`), `{@inheritdoc}`, a text with `@license`,
   `copyright`, `(c)` or `SPDX` before it stops, and a section divider (D396).
6. **A text that only repeats the name is no description** (D563): after
   the removal of spaces, `_` and case, it is equal to the name of the
   class, alone or with one of these words before or after it: `Class`,
   `Interface`, `Trait`, `Enum`, `Controller`, `Model`, `Table`, `Entity`,
   `Component`, `Helper`, `Behavior`, `Command`. The suffix of the class
   can be missing (`Orders Controller`, `Orders Model` for `OrdersTable`).
   When such a line comes first and other text comes after it, only the
   line goes: `Class Entity`, then `The base class of a book.` gives the
   second text. A first line `Class X` with one name also goes when `X` is
   an old name of the class (D601).

**Why step 6.** Editors and `bin/cake bake` write such blocks: `Class
Order`, `Articles Controller`. In one public CakePHP app, 168 of 519
blocks above a class only repeat the name. Such a text answers nothing of
question 2, and it would hide from the person that the part has no
description (confirmed by the owner on 2026-12-23).

A comment with `//`, `#` or `/* … */` above a class is no description: PHP
itself does not give it as a doc comment. The core cuts the first sentence
(02b). With no text, the map says "no description in the code" (D52).

Example (made up), `app/Models/Order.php`:

```php
<?php

namespace App\Models;

use Illuminate\Database\Eloquent\Model;

/**
 * One purchase of a customer: its lines, its total and its state.
 *
 * @property int $total
 */
#[ObservedBy([OrderObserver::class])]
final class Order extends Model
```

The description is `One purchase of a customer: its lines, its total and
its state.`

**Nothing else is special for PHP** (D564). There is no template, no line
of the hook and no rule of the skill for PHP: the skill tells no agent to
write a PHPDoc block. An agent runs `ikarita describe
app/Models/Order.php '<what it does>' --by <tool>/<model>`, as for each
language. A missing description does not make CI fail by default (29b). In
the skill, only two sentences change: the languages that the map does not
read then name only Python, and `exact` also names a class name of PHP.

# The hash of the code

An entry holds the hash of the code that its text describes. The hash
leaves out the comments, from the parsed tree of the reader (29a, D595).
The PHP reader does it like this (D564, D598):

| In the file | In the hash |
| --- | --- |
| `//`, `#`, `/* … */`, `/** … */`: each node `comment` of the tree | **out** |
| An attribute `#[Route('/orders')]` | in: it is code, and its node is `attribute_list`, not `comment`. A search for `#` in the text would be wrong |
| `declare(strict_types=1);`, `<?php`, `<?=`, `?>` | in |
| `//` or `#` in a string, a heredoc or a nowdoc | in: it is text of the program |
| HTML around the PHP code (nodes `text`), also `<!-- … -->` | in, byte for byte: the app sends it to the browser |
| A comment that a tool reads: an annotation from before PHP 8 (`@ORM\Column(…)`, `@Route(…)`: a tag with a capital letter); the header `Plugin Name:`, `Theme Name:` or `Template Name:` of WordPress | in |

- This holds for each `.php` file that parses, also a template of CakePHP
  and a file of `config/`.
- **These keep the hash of their bytes** (29a): a file with an error node
  (not the gap `list:`, D558), a file over a limit or not in UTF-8, and
  each template that the reader does not parse (`*.blade.php`, Twig,
  `.phtml`). So `{{-- … --}}` and `{# … #}` are in the hash.

# Related

- [The Apps](/spec/31a-php-reader.md), [the relations](/spec/31c-php-relations.md)
- [Content and static folders](/spec/28a-content-and-static-folders.md)
- [The description file](/spec/29a-description-file.md)
