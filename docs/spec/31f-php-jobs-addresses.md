---
type: Spec
title: "ikarita spec 31f — the PHP reader, release C: jobs, addresses, content folders, the calls of the JavaScript"
description: "What release C of the PHP reader adds: the declared schedules of Laravel and Symfony as jobs (CakePHP declares none), why a queue and an event are no job, the services that PHP code reaches by an address, the content folders that PHP code reads with the fact shown at, the dashed line from the JavaScript of an app to its PHP route, and the import map of Symfony. The sixth of seven files on the PHP reader; the owner accepted the plan on 2026-12-23."
tags: [ikarita, spec, php, issue-9]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-24T09:28:00+09:00" }
---

This file is the sixth of seven files on the PHP reader (release C,
`0.1.0-alpha.22`). It
needs releases A and B. **Built** on the branch `feat/php-c`
(2026-12-24), as this file says. The code is in `crates/reader-php/src/`
(`jobs.rs`, `jobs/`, `parse/collect.rs`, `parse/address.rs`,
`parse/reads.rs`, `reads.rs`), `crates/reader-js/src/importmap.rs` and
`calls.rs` and `folder_parts.rs` of the core.

# Jobs from declared schedules (D580, D206)

A schedule of Laravel and Symfony is PHP code. It still counts as a
declared schedule, because the framework has one fixed place for it and
the time is a fixed text, as `config/schedule.rb` of whenever (27e, D418).
A time in other code does not count.

| Source | One job for each | Kind and word | Label |
| --- | --- | --- | --- |
| Laravel: `Schedule::…` in `routes/console.php`; `$schedule->…` in `withSchedule` of `bootstrap/app.php` and in `schedule()` of `app/Console/Kernel.php` | `command`, `job`, `call`, `exec` with a frequency; also `Artisan::command(…)->daily()` | `laravel-schedule`, `Laravel schedule` | the text of `->name('…')`; else the command name, the class name or the program; a closure: `closure at line N` |
| Symfony: `#[AsCronTask('0 2 * * *')]`, `#[AsPeriodicTask('1 day')]` on a kept class or a method of it | attribute | `symfony-schedule`, `Symfony schedule` | the command name of `#[AsCommand]`, else the class name |
| Symfony: `RecurringMessage::cron(…)`, `::every(…)` in a class with `#[AsSchedule]` | call with a fixed text | the same | the class of the message |

- **The facts** (27e, D478): `local-schedule`, as the code writes it
  (`dailyAt('03:10')`, `weekly()->mondays()->at('13:00')`, `0 2 * * *`);
  `environment` (`environments('production')`, `env: 'prod'`); `class` or
  `command`; `schedule-file`. There is no UTC word: the time zone belongs
  to the app.
- **The relation `runs`** (exact) goes to the file of the class, or to the
  file whose command has that name (31e, D579). A command of the framework
  or of a package (`model:prune`), an `exec` and a closure go to the App.
  A class that is not on the map: `jobs whose code is not on the map`.
- **CakePHP declares no schedule.** Its manual tells to use the crontab of
  the server. The map then has the general entry `cron jobs of the server:
  no file of the repository declares them`, for each repository with a PHP
  App of release C. The same is true for plain PHP.
- A command, a class or a time that the code makes when it runs gives no
  job: the entry `job schedules in code` (27e).

As built (D657):

- The schedules with one label are one job of the App, with each time and
  each file on its card.
- `Schedule::daily()->group(function …)` gives its time to each job in it,
  before the time of the job. `$schedule` in a provider of a package
  counts too. A schedule in a loop with a fixed command is one job.
- The label of an attribute on a method is `Class::method`. The message
  inside `new RedispatchMessage(new Report(), …)` is `Report`.

**Queues and events are no job (D581).** `ShouldQueue` of Laravel, a
message of Symfony Messenger and a job of `cakephp/queue` run when code
sends them, not on a declared time. They stay files, in a folder with a
clear word (`queued jobs`, `message handlers`), and the lines of 31c show
who sends them and who handles them. The service that holds the queue
(`QUEUE_CONNECTION`, `MESSENGER_TRANSPORT_DSN`) is in the environment: a
package or an extension of the catalog shows it (31c), else nothing.

# Services by address (D582)

The address rule of 22a gets the PHP forms:

| Item | PHP |
| --- | --- |
| Request names | the methods and functions `get`, `post`, `put`, `patch`, `delete`, `head`, `request`, `send`, `baseUrl`, `requestAsync`, `getAsync`, `postAsync`; `file_get_contents`, `fopen`, `curl_init`; `new Request`, `new SoapClient` |
| A curl option | the third argument of `curl_setopt($c, CURLOPT_URL, …)`; the key `CURLOPT_URL` of `curl_setopt_array` |
| An option of a client | the keys `base_uri`, `base_url` and `baseUri` of an array that is an argument; `base_uri:` below `scoped_clients` in a `.yaml` file of `config/` |
| A template | `"{$base}/v1"`, `"$base/v1"`, `$base . '/v1'`, `sprintf('%s/v1', $base)`: the head of the first part |
| A default | `env('X', 'https://…')`, `$x ?? 'https://…'`, `$x ?: 'https://…'` |
| A binding | a local variable, a `const`, a property with a default (`$this->base`, `self::BASE`) of the same file, at most 4 names |

- The method `get` is also a method of each container and collection. This
  does no harm: a call counts only when its argument is an address.
- `config('services.acme.url')` gives nothing: the value is in another
  file, often from the environment. The general entry `services that the
  code reaches by an address from configuration or a variable` says it. An
  address of the catalog that is a fixed text in `config/` counts from the
  App.
- The walk of the addresses runs only for a file with `://` outside its
  comments (27e). The local addresses of D441 also get the PHP forms.
- **A sample is no address** (D659): each new Laravel app has
  `https://sqs.us-east-1.amazonaws.com/your-account-id` in
  `config/queue.php`. A text with `/your-` gives nothing.
- A name with two values in one function gives no address.

# Content folders (D583)

The rule of 28a, with the PHP forms. The core makes the folder, its facts
and `shown at` (D541): the walk goes over `class-name`, `import` and
`constant` lines from the file that reads to the controller with a route.

| Item | PHP |
| --- | --- |
| Calls | `file_get_contents`, `file`, `fopen`, `readfile`, `scandir`, `glob`, `opendir`, `parse_ini_file`, `simplexml_load_file`; `new DirectoryIterator`, `new RecursiveDirectoryIterator`, `new SplFileObject`; `File::get`, `json`, `files`, `allFiles`, `glob`; `->in(…)` of a `Finder`; `Yaml::parseFile` |
| Starts of a path | `__DIR__`, `dirname(__DIR__)`; `base_path`, `resource_path`, `app_path`, `database_path`, `public_path`, `config_path` (Laravel); `$this->getParameter('kernel.project_dir')`, `%kernel.project_dir%` in an `#[Autowire]` with a binding (Symfony); `ROOT`, `CONFIG`, `RESOURCES`, `WWW_ROOT` (CakePHP) |

- `storage_path(…)`, `storage/`, `var/`, `tmp/` and `logs/` hold data that
  the app writes: they are no content.
- A view folder and a translation folder are no content folder. The
  framework reads them, and the controllers list the views (31e).
- `shown at` needs the routes of release B. This is why content comes in C.
- **A plain path** (`'content/a.md'`) counts only when the repository holds
  it from the folder of the file, of the App or of its served folder
  (D659). A `Finder` counts only with one of the starts above.
- A folder with a template that a part shows is no content folder (28a,
  D658).

# The calls of the JavaScript (D584)

A `Laravel app`, a `Symfony app` and a `CakePHP app` are servers of the
JavaScript in their box (22c, case 3, as D421 and D480 for Rails). So
`fetch('/api/orders')` in `resources/js/cart.js` gets the dashed line to
`OrderController.php`. The match of 22c learns two forms of a segment:
`{x?}` matches one segment or none, and a last `*` or `**` of CakePHP
matches the rest. `orders.{_format}` matches `orders.json`. A route with
`…` matches no path.

The JavaScript reader reads `importmap.php` of a Symfony app as data (as
D420): `'app' => ['path' => './assets/app.js']` names a file; an item with
only `version` is a package, with its version for the catalog.

# Plain PHP with no framework

**Plain PHP with no framework** (from release A) gets a box, folders,
files, class names, functions, `require` lines, packages and descriptions.
It gets no routes (each file is its own address), no views and no jobs.
Release C adds its services by address and its content folders. WordPress
gets only these rules (31g, "Out of scope").

# The order of work

Each slice ends with a commit and with passing tests.

| # | Slice | Its proof |
| --- | --- | --- |
| 1 | **The button of the card** covers no text when the card is scrolled | A browser test in three engines |
| 2 | **One parse for each file:** the calls of a provider, a kernel and a configuration file come with its facts | The speed, before and after |
| 3 | **Rails shows `…`** for a part of a path that is not fixed, as PHP (it changes D445) | `ruby-rails-routes` |
| 4 | **The jobs** of Laravel and Symfony | `php-laravel-schedule`, `php-symfony-schedule` |
| 5 | **The services by address,** and the local addresses | `php-addresses` |
| 6 | **The content folders** with `shown at` | `content-laravel` |
| 7 | **The calls of the JavaScript** and `importmap.php` | the three examples of release B |
| 8 | **The end:** the speed test, the real apps, the pictures 40 and later, the README, the guide, `llms.txt`, 31g and the rows of the other specs | All tests, also the browser suite in three engines |

# Examples and tests

`php-laravel-schedule`, `php-symfony-schedule`, `php-addresses`,
`content-laravel` and a `fetch` in
the examples of release B. Each row of the tables has a test. The speed
test of 31d has an address in each tenth file and 34 schedules.

**The proof on real apps** (2026-12-24). Monica: 19 of 19 schedules, its
151 changelog files with the routes that show them, and Telegram, Stripe,
Cloudflare Turnstile and Gravatar by address. BookStack: 10 lines from its
JavaScript to the controller, each one right, and 3 content folders.
Passbolt: GitHub and Google by address. wallabag: its own update address.
Monolog: Telegram, IFTTT and Mandrill. A Laravel 9 app with a Nuxt 2
frontend: no schedule (its one line is a comment) and no false service.

# Size and speed

- **The binary:** 19 942 416 bytes, 0.17 MB more than release B. The whole
  PHP reader adds 2.29 MB; the limit is 2.6 MB (the lead, 2026-12-24).
- **The speed:** release C does more work with the same processor time as
  release B: Monica 7 % less, Passbolt and BookStack the same, wallabag 1 %
  more (2026-12-24, the third best of 9 runs). The savings: a provider, a
  kernel, a plugin class and a route file of `config/` are parsed one time
  and not two, and a file with an address only in a comment (for example
  the one of its licence) is not walked again.
- The speed test of 31d took 1.04 to 1.30 s for the first run in its new
  repository, on a computer with other work (release B: 1.02 to 1.16 s).

# Related

- [Routes and views](/spec/31e-php-routes-views.md), [the decisions](/spec/31g-php-decisions.md)
- [The jobs](/spec/21c-jobs.md), [the addresses](/spec/22a-addresses.md)
- [Content folders](/spec/28a-content-and-static-folders.md)
