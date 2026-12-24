---
type: Spec
title: "ikarita spec 31c — the PHP reader: relations, packages, services, databases and variables"
description: "Which relations the PHP reader gives: a class name that the name rules of PHP and the autoload map of composer.json resolve to a file (exact), a require of a fixed path (exact with __DIR__), the names that CakePHP resolves by its convention and function calls (approximate), the packages of the repository; what facades, container bindings and configuration give and do not give; and the facts for the catalog join: the packages of composer.json, the engine of the database, the environment variables, the new ecosystem packagist and its first rows. The third of seven files on the PHP reader; the owner accepted the plan on 2026-12-23."
tags: [ikarita, spec, php, issue-9]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-24T20:54:26+09:00" }
---

This file is the third of seven files on the PHP reader (release A).
[31a](/spec/31a-php-reader.md) gives the Apps and
[31b](/spec/31b-php-inside.md) the kept files.

# The facts

| Fact | From → to | Exact | Place |
| --- | --- | --- | --- |
| `class-name` (new in 02b, D565) | file → file, by a class name | **yes** | the `use` line; with none, the first such name |
| `import` (D217) | file → file, by a `require` with `__DIR__` | yes | the line |
| `constant` (02b) | file → file, by a name that a framework resolves, a function call, or a `require` of a plain path | **no**: dashed | the line |
| `package-dependency` (D217) | App → App, by `composer.json` | yes | the line of the name in `require` |

For one `from`, `to`, fact and file, the reader gives the fact with the
lowest line. A file never relates to itself (D132).

# Class names

## Why this is exact in PHP

This is the main difference from Ruby (D403), and it has two reasons:

1. **The language gives one full name.** The manual of PHP ("Name
   resolution rules") says: a name with a leading `\` is the full name;
   else the import table (`use`) translates its first part; else the name
   of the current namespace comes before it. For a class there is no
   search in outer scopes or ancestors, and no fallback to the global
   namespace (only functions and constants have it).
2. **Composer gives one file.** `autoload.psr-4` maps a namespace to a
   folder, and PSR-4 says that the rest of the name is the path. PSR-4
   needs the same case, so the match is exact in case.

So the line is solid. **Measured** on public apps (the kept folders; a
scan of the text): each file with a class has the path of its name (2 213,
510, 33 and 237 files).

| Public app | Files | Lines from a `use` | More lines from a name with no `use` |
| --- | --- | --- | --- |
| A large Laravel app | 2 213 | 9 151 | 1 310 |
| A Laravel app | 530 | 1 521 | 309 |
| The Symfony demo | 33 | 53 | 5 |
| A Symfony app | 237 | 400 | 104 |
| A plain library | 125 | 301 | 175 |

The last column is a class of the same namespace: PHP needs no `use` for
it. Without it, a map of a library loses one third of its lines. So the
reader follows both.

## The references

In each kept file, outside comments and strings:

- each `use` of a class: `use A\B;`, `use A\B as C;`, a list with `,`, a
  group `use A\{B, C as D};`. A `use function` and a `use const` are no
  class;
- each class name in `new`, `extends`, `implements`, `use` of a trait,
  `X::method()`, `X::CONST`, `X::class`, `instanceof`, `catch`, a type of
  a parameter, a property or a return, and an attribute (`#[X(…)]`).

`self`, `static`, `parent` and the built-in types are no reference. A
class name in a PHPDoc block (`@var Order`) and in a string
(`'App\Models\Order'`) is no reference.

So the relations of the models need no rule of their own in Laravel and
Symfony: `$this->hasMany(Line::class)`, `#[ORM\ManyToOne(targetEntity:
Category::class)]` and the type `Order $order` name the class.

## The resolution (D566)

The full name of a reference goes through these steps. The first file wins.

1. **The map of the App.** The longest prefix of `psr-4` that the name
   starts with, then each of its folders in the written order: the rest of
   the name with `/` in place of `\`, and `.php`. A shorter prefix is next,
   as in Composer. Then `psr-0` (an `_` in the last part is also a `/`).
2. **The maps of the packages of the repository** that the App names
   (below), also through another package, then the map of a `composer.json` in a folder above it.
3. **The declarations.** Exactly one kept file of the App declares the
   name: this gives `classmap`, `files` and an App with no `composer.json`.
4. Else nothing: a class of PHP, of the framework or of a package.

The result must be a kept file. A left-out file (a migration, a test, a
seeder) gives nothing. The item of `found` has the full name
(`App\Models\Order`); its word on the card is `class`.

## No line to a base class of the app

As D424 (D571). A class whose `extends` names `Controller` in the folder
`Http/Controllers` of a Laravel app, or `AppController`, `AppView` or
`AppHelper` of a CakePHP app, gets no line for this reference and its
`use`; it gets the fact `base-class`. In the large Laravel app, 498 files
have this line. Another reference to that class keeps its line.

# Names that CakePHP resolves by its convention

A CakePHP controller reaches its table with a word and no class name:
without this rule, release A draws no line from a controller to a table.
In one public CakePHP app, this rule gives 809 such names, and 503
lines between files that no class name gives.

| Form | File |
| --- | --- |
| `fetchTable('Orders')`, `getTableLocator()->get('Orders')` | `Model/Table/OrdersTable.php` |
| `$this->Orders` in `OrdersController` | the same: the default table of a controller has its name |
| `belongsTo('Customers')`, `hasOne`, `hasMany`, `belongsToMany` in a table class; the key `className` wins | the table of that name |
| `loadComponent('Cart')` | `Controller/Component/CartComponent.php` |
| `loadModel('Orders')` (before CakePHP 5) | as `fetchTable` |
| `addBehavior('Priced')` | `Model/Behavior/PricedBehavior.php` |

`'Shop.Orders'` and `'Acme/Shop.Orders'` name a plugin: the namespace
`Shop\` or `Acme\Shop\`. A word with no plugin is in `src/`, also when a plugin says it: this is
the rule of CakePHP. The default table of a controller is in the namespace
of the controller. The name must be a fixed text. The relation has
the fact `constant` (dashed), and its item of `found` is the call as
written (`fetchTable Orders`): a name with a space already shows without
the word `constant` (D444, D567).

# Functions

PHP code also shares plain functions (`app/helpers.php`). A call
`format_price($x)`, or a `use function`, whose name exactly one kept file
of the App declares (first in the current namespace, then in the global
one, as PHP does) gives a dashed relation, with `found.name` = `function
format_price` (D568). Without it, a file of helpers would show "used by
0", which is false for question 4. A method call `$x->total()` gives
nothing: the reader does not know the type of `$x`.

# require and include

| Form | Path (D569) | Exact |
| --- | --- | --- |
| `require __DIR__ . '/x.php'`, `dirname(__FILE__) . '/x.php'`, `dirname(__DIR__) . '/x.php'`, `dirname(__DIR__, 2) . …` | from the folder of the file | yes |
| `require 'lib/x.php'`, `'./x.php'`, `'../x.php'` | the first that the tree holds: from the folder of the file, the App folder, the static folder. PHP uses the include path and the folder of the script that started | no |
| `ROOT . '/x.php'` with `define('ROOT', __DIR__)` or a `const` in the same file | as the first row | yes |

`require`, `require_once`, `include` and `include_once` are equal here. A
path in `vendor/` gives nothing. Another argument gives the entry
`requires whose path is not a fixed text`, at the first such line of each
file. A path that starts at `__DIR__` and finds no file gives the entry
`requires of a file that the repository does not hold`.

# Facades, the container and the configuration

What the map shows and what it does not (D570):

| Code | The map |
| --- | --- |
| A type in a constructor: `__construct(PriceList $prices)` | an exact line to the class or the interface |
| `$this->app->bind(Gateway::class, StripeGateway::class)` in a provider | two exact lines from the provider: to the interface and to the class |
| `class StripeGateway implements Gateway` | an exact line to the interface |
| The class that the container gives for an interface | **no line** from the user of the interface to the class: both have a line to the interface. The entry below names it |
| A facade of Laravel (`Cache::get`) | no line: the framework. `DB`, `Schema` and `Redis` count for the database (below) |
| A facade of the app whose `getFacadeAccessor` returns `Cart::class` | the lines come from the class names |
| A facade that returns a word (`'cart'`), and `app('cart')` | **no line**; the entry |
| `use Facades\App\Support\Cart;` (a real-time facade) | the line to `App\Support\Cart` |
| A class named in `config/`, `services.yaml` or `bundles.php` | **no line**: configuration is not a part. The entry |

An event and its listener both name the event class, so both have a line
to it: `OrderPaid::dispatch()` in the controller, `handle(OrderPaid
$event)` in the listener. A person sees who sends an event and who gets
it (D581). The same is true for a queued job and for a message of Symfony.

# The packages of the repository

A `package-dependency` from App A to App B when `require` of A names the
`name` of the `composer.json` of exactly one App B. `require-dev` does not
count. This covers a repository of type `path` and a monorepo.

# Packages as services and databases

The reader gives `PackageFact`s (21a) with the new ecosystem `packagist`
(D572).

| Kind | From | Fact |
| --- | --- | --- |
| Declared | the App | each package of `require`, with its version text; `place` = its line in `composer.json` |
| Used | the file | a class name whose start is the `lib` of a `packagist` row, when the App names that package, or another package of the same service (D607: `laravel/cashier` brings `stripe/stripe-php`) |

The App never declares its framework as a database: only a file that uses
it has the line.

- **An error or a type is no use** (D771). A class whose name ends with
  `Exception`, a query and a collection of the ORM, and the contracts of a
  database do not prove that the file reads or writes.
- **The column `lib`** of `packages.txt` holds the namespace of the
  package (`Stripe`, `Aws\S3`), on each row, as for `rubygems` (D408).
- **`aws/aws-sdk-php` holds each service of AWS.** Its rows have a
  `variant` (`s3`, `ses`, `sqs`). The reader gives as `variants` the
  services whose namespace the code of the App names (`Aws\S3\…`). With
  none, there is no relation.
- **An extension of PHP** (`ext-pdo_pgsql`, `ext-redis`, `ext-mongodb`) is
  in `require` as a package, so it is a row as well.

## The engine of the database (D573)

Three frameworks have one virtual row with the engine as `variant`:

| Package | `lib` | A file that uses the database names |
| --- | --- | --- |
| `laravel/framework` | `Illuminate\Database` | `Illuminate\Database\…`, `Illuminate\Foundation\Auth\User`, the facades `DB` and `Schema`. The facade `Redis` counts for `ext-redis` or `predis/predis` |
| `doctrine/orm`, `doctrine/dbal` | `Doctrine\ORM`, `Doctrine\DBAL` | these namespaces |
| `cakephp/cakephp` | `Cake\ORM` | `Cake\ORM\…`, `Cake\Datasource\ConnectionManager` |

So each model has a line to the database. The engine comes from the first
step that gives one:

1. **A fixed text in the configuration.** Laravel: `default` of
   `config/database.php`, then the `driver` of that connection. Symfony:
   each `driver:` in `config/packages/doctrine.yaml`, by a scan of lines.
   CakePHP: `driver` of `Datasources.default` in `config/app.php`
   (`Mysql::class`, `'Cake\Database\Driver\Postgres'`).
2. **One extension of PHP** in `require` (`ext-pdo_mysql`, `ext-pgsql`).
3. **The example of the environment:** `.env.example` in the App folder or
   in its `config/` (confirmed by the owner on 2026-12-23). The reader
   looks only at the lines `DB_CONNECTION=` and `DATABASE_URL=`. It takes
   the value of the first, or the word before `://` of the second, and
   only when this word is in a fixed list (`mysql`, `mariadb`, `pgsql`,
   `postgres`, `postgresql`, `sqlite`, `sqlite3`, `sqlsrv`, with `pdo_`
   or not). It keeps nothing else: no name, no password, no address. It
   never opens `.env`.
4. **The default of the framework configuration**: `env('DB_CONNECTION',
   'sqlite')` gives `sqlite`.

- Laravel lists five connections in each new app. The reader takes only
  the default one: a box for each would be four false boxes.
- **Steps 1 (CakePHP only), 3 and 4 give a default, not a proof:** the
  server can choose another engine. The map shows the engine **with a
  note** (confirmed by the owner on 2026-12-23): the card of the database
  has the fact `default-of`, with the words `engine by default (the
  environment can change it)` and the path of the file. "What the map did
  not look for" has the entry below, at that line. An engine with no doubt
  has the fact `schema`, with the words `engine set in`.
- **The configuration file can be in another folder:** the first file of the
  App whose path ends with `config/database.php`, in any case
  (`app/Config/database.php`). CakePHP: `config/app.php`, else
  `config/app.default.php`.
- **Plain PHP** (D606): `new PDO('mysql:host=…')` gives the engine from the
  word before the first `:` and nothing else of the text; `mysqli`,
  `mysqli_connect`, `pg_connect`, `sqlsrv_connect` and `SQLite3` name it by
  themselves. The map says `ext-pdo_mysql in db.php` when there is no
  `composer.json`.
- With no step: the entry `database packages that do not name their
  engine` (21a). This is the normal case of a Symfony app whose only sign
  is `DATABASE_URL`.

## The first rows

Each name is checked on packagist.org on 2026-12-23, with its namespace.

| Target | Package → `lib` |
| --- | --- |
| `stripe` | `stripe/stripe-php` → `Stripe`; `laravel/cashier` → `Laravel\Cashier` |
| `paddle` | `paddlehq/paddle-php-sdk` → `Paddle\SDK`; `laravel/cashier-paddle` → `Laravel\Paddle` |
| `lemon-squeezy`, `paypal` | `lemonsqueezy/laravel` → `LemonSqueezy\Laravel`; `paypal/paypal-server-sdk` → `PaypalServerSdkLib` |
| `resend` | `resend/resend-php`, `resend/resend-laravel` → `Resend`; `symfony/resend-mailer` |
| `postmark`, `mailgun`, `sendgrid` | `wildbit/postmark-php` → `Postmark`; `mailgun/mailgun-php` → `Mailgun`; `sendgrid/sendgrid` → `SendGrid`; `symfony/postmark-mailer`, `symfony/mailgun-mailer`, `symfony/sendgrid-mailer` |
| `amazon-ses` | `aws/aws-sdk-php` with `ses`; `async-aws/ses` → `AsyncAws\Ses`; `symfony/amazon-mailer` |
| `s3` | `aws/aws-sdk-php` with `s3`; `async-aws/s3` → `AsyncAws\S3`; `league/flysystem-aws-s3-v3` → `League\Flysystem\AwsS3V3` |
| `amazon-sqs` | `aws/aws-sdk-php` with `sqs`; `async-aws/sqs` → `AsyncAws\Sqs`; `symfony/amazon-sqs-messenger` |
| `twilio`, `vonage` | `twilio/sdk` → `Twilio`; `vonage/client`, `vonage/client-core` → `Vonage` |
| `openai`, `anthropic`, `google-gemini` | `openai-php/client`, `openai-php/laravel` → `OpenAI`; `anthropic-ai/sdk` → `Anthropic`; `google-gemini-php/client` → `Gemini` |
| `google-cloud-storage` | `google/cloud-storage` → `Google\Cloud\Storage`; `league/flysystem-google-cloud-storage` |
| `azure-blob-storage` | `microsoft/azure-storage-blob` → `MicrosoftAzure\Storage\Blob`; `league/flysystem-azure-blob-storage` |
| `cloudinary` | `cloudinary/cloudinary_php` → `Cloudinary`; `cloudinary-labs/cloudinary-laravel` |
| `auth0`, `workos`, `firebase` | `auth0/auth0-php` → `Auth0\SDK`; `auth0/login` → `Auth0\Laravel`; `workos/workos-php` → `WorkOS`; `kreait/firebase-php`, `kreait/laravel-firebase` |
| `google-sign-in`, `facebook-sign-in` | `league/oauth2-google`, `league/oauth2-facebook` |
| `sentry`, `bugsnag`, `rollbar` | `sentry/sentry`, `sentry/sentry-laravel`, `sentry/sentry-symfony` → `Sentry`; `bugsnag/bugsnag`, `bugsnag/bugsnag-laravel` → `Bugsnag`; `rollbar/rollbar`, `rollbar/rollbar-laravel` → `Rollbar` |
| `posthog`, `segment`, `mixpanel` | `posthog/posthog-php` → `PostHog`; `segmentio/analytics-php` → `Segment`; `mixpanel/mixpanel-php` → `Mixpanel` |
| `algolia`, `meilisearch`, `typesense`, `elasticsearch` | `algolia/algoliasearch-client-php`, `algolia/scout-extended`, `algolia/search-bundle` → `Algolia`; `meilisearch/meilisearch-php` → `Meilisearch`; `typesense/typesense-php` → `Typesense`; `elasticsearch/elasticsearch` → `Elastic\Elasticsearch`; `cakephp/elastic-search` → `Cake\ElasticSearch` |
| `rabbitmq` | `php-amqplib/php-amqplib` → `PhpAmqpLib`; `symfony/amqp-messenger` |
| `pusher`, `ably`, `telegram` | `pusher/pusher-php-server` → `Pusher`; `ably/ably-php` → `Ably`; `irazasyed/telegram-bot-sdk` → `Telegram\Bot` |
| `redis` | `predis/predis` → `Predis`; `ext-redis` → `Redis`; `laravel/horizon` → `Laravel\Horizon`; `symfony/redis-messenger` |
| `mongodb` | `mongodb/mongodb` → `MongoDB`; `mongodb/laravel-mongodb` → `MongoDB\Laravel`; `doctrine/mongodb-odm-bundle`; `ext-mongodb` |
| `postgresql`, `mysql`, `sqlite`, `sql-server` | the framework rows with their variants; `ext-pdo_pgsql`, `ext-pgsql`; `ext-pdo_mysql`, `ext-mysqli`; `ext-pdo_sqlite`, `ext-sqlite3`; `ext-pdo_sqlsrv`, `ext-sqlsrv` |

A row with no `lib` here gets the namespace of its `composer.json`. No
row: `guzzlehttp/guzzle` and `symfony/http-client` (general clients),
`laravel/socialite`, `laravel/scout`, `league/flysystem` and
`symfony/mailer` (they reach the service that the configuration chooses).

# Variables

A `VariableFact` (21a) for each fixed name in `env('X')`, `getenv('X')`,
`$_ENV['X']`, `Env::get('X')`, `#[Autowire(env: 'X')]`, and, in a `.yaml`
file of `config/` of a Symfony app, `%env(X)%` with or without processors
(`%env(resolve:X)%`), by a scan of lines (D574). `from` is the file. A
read in `config/` gives a fact from the App (as D411): Laravel tells to
call `env` only there. `$_SERVER` is not read: it mostly holds the request.

# What the map did not look for

| Text | Place |
| --- | --- |
| `classes and functions that a service container, a facade, a hook or a name in a string gives` | the repository (general) |
| `PHP code in configuration files` | the repository (general); until release B also the route files and the templates |
| `the content of Blade, Twig and PHP templates` | the repository (general), from release B (31e) |
| `requires whose path is not a fixed text` | the first of each file |
| `requires of a file that the repository does not hold` | each line |
| `the database engine that the environment chooses: the map shows the default of the configuration` | the line of the default |
| `database packages that do not name their engine`, `environment variables with a name that is not a fixed text` | as 21a |
| `cron jobs of the server: no file of the repository declares them` | the repository (general), from release C (31f) |
| `addresses whose host is not a fixed text`, `content folders that the code names by a path that is not a fixed text`, `job schedules in code` | as 22a, 28a and 27e, from release C |

SQL tables stay out (D45): an Eloquent model, a Doctrine entity and a
CakePHP table are files of the map, not tables.

# Related

- [The Apps](/spec/31a-php-reader.md), [routes and views](/spec/31e-php-routes-views.md)
- [Services and databases](/spec/21a-services-databases.md), [the catalog](/spec/21b-catalog.md)
- [The constants of Ruby](/spec/27c-ruby-relations.md)
