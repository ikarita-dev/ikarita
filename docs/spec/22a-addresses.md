---
type: Spec
title: "ikarita spec — outside services found by an address in the code"
description: "How 0.1.0-alpha.8 finds the outside services that the code reaches by an address: what an address is, where it counts and where it does not, the host and nothing more, the request rule for an address that no catalog names, the address facts of the Rust, Go and JavaScript readers, the hosts of the Wrangler routes, the address join of the core, the web address part, the relations and facts, the entries of what the map did not look for, and the tests. The first of four files on 0.1.0-alpha.8."
tags: [ikarita, spec, alpha-8]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-27T02:45:36+09:00" }
---

This file is the first of four files on `0.1.0-alpha.8` (D213, D288,
D300): the services found by an address, the line from a website to the
API that it calls, and the pages of frameworks.

| File | What it specifies |
| --- | --- |
| `22a` (this file) | The addresses: what counts, the facts of the readers, the own address, the address join, the web address part, the relations and the entries |
| [22b](/spec/22b-hosts.md) | The hosts of the catalog: the file, its format, the match, the review, the first rows, the hosts that are not services |
| [22c](/spec/22c-website-api-pages.md) | The line from a website to its API, and the pages and routes of Next.js, Astro and SvelteKit |
| [22d](/spec/22d-addresses-view.md) | The card, the pictures, the committed pages, the data versions, the size of the script, the speed, and what waits |

`0.1.0-alpha.8` builds on `0.1.0-alpha.7` ([21a](/spec/21a-services-databases.md)
to [21d](/spec/21d-services-view.md)): the catalog, the service parts, the
`Not known from the code` section and the variables. Each rule that the
lead took from the night plan is "decided by the lead while the owner
slept"; each other rule is "proposed by the lead while the owner slept".
The owner has confirmed none of them (D300 to D319).

# The rules that hold for each address

- **Code facts only** (D272). An address comes from a string in a code
  file that the map keeps, or from a value of a Wrangler file. The tool
  uses no network: it never resolves a host and never opens an address.
- **The host, and nothing more** (D301). The tool keeps the host of an
  address, in lowercase. It never keeps the path, the query, the fragment,
  the port, a user name or a password. A path or a query can hold a key,
  an id or a person's data; a host holds none of them.
- **No connection string** (D301). Only the schemes `http`, `https`, `ws`
  and `wss` count. A string with `postgres://`, `mysql://`, `mongodb://`,
  `redis://`, `libsql://` or `amqp://` is never read: such a string often
  holds a password. The databases stay the work of the packages (21a).
- **A false box is worse than a missing box** (D304). Each rule below
  leaves an address out when the code does not show that it is a service.

# What an address is

An **address** is a string of the code whose text starts with `http://`,
`https://`, `ws://` or `wss://` (the scheme in any case), directly at its
first character, with a host after it. The host is the text after `//`
up to the first `/`, `?`, `#` or the end; a `user@` before it and a `:port`
after it are cut off.

| String | Address | Host |
| --- | --- | --- |
| `"https://api.stripe.com/v1/charges"` | yes | `api.stripe.com` |
| `` `https://api.nasa.gov/planetary/apod?date=${day}` `` | yes | `api.nasa.gov` |
| `"https://"` | no: no host | |
| `"see https://docs.acme.dev"` | no: the string does not start with the scheme | |
| `"postgres://user:pw@db.acme.dev/app"` | no: not a scheme of the list | |
| `` `https://${region}.api.acme.dev/x` `` | no: the host is not a fixed text (entry below) | |

**The host must be a fixed text** (D302). In a template string or a format
string, the text from the scheme to the end of the host must hold no
substitution (`${…}`, `{…}`, `%s`). Else the string gives no address, and
the reader adds the entry `addresses whose host is not a fixed text`, with
the place of the first such string of each file.

**A host that is never a service** (D302). The reader drops each host of
this list, with no entry:

- `localhost`, and each host that ends with `.localhost`;
- an IPv4 address (`127.0.0.1`, `10.0.0.5`) or an IPv6 address in `[ ]`;
- a host with no `.` (`http://api:8080`: a name of a local network or a
  Compose file);
- a host whose last label is `test`, `example`, `invalid`, `local` or
  `internal`, and `example.com`, `example.net`, `example.org` and each
  host that ends with one of them (RFC 2606, RFC 6761).

The own hosts of the repository (below) are checked before this list, so
an example repository can serve `shop.example.com` and call it.

## Where a string does not count

The rules of D272 and the lead's position (D301): an address counts only
where the code can call it. These strings never count:

| Where | Why |
| --- | --- |
| A comment, a doc comment, `#[doc = "…"]` | text for a person |
| JSX text, and the value of a JSX attribute (`<a href="https://…">`, `<Script src="https://…">`) | a link or a script for the browser of a person, not a call of the code |
| An HTML file, a template of a server (Askama), Markdown | the same; the readers do not read them as code |
| The module name of an `import`, an `export … from`, a `require`, an `import(…)` | a package or a script, not a service |
| A Rust attribute (`#[serde(rename = "https://…")]`) | not a value of the program |
| A Rust test module or test function (04b), a Go `_test.go` file, a JavaScript file that `19b` leaves out (tests, stories, configuration, scripts, build output) | the map keeps no test and no tool (D35, D203) |
| A file that the map does not keep | the same |

So a service that only a person opens (a footer link, a booking page, a
GitHub repository, an invitation to a chat) gives no box.

# The request rule

An address can be a call of a service or a link that a person opens. The
code says which one only by what it does with the string. So an address
counts in one of two ways (D303, D305):

| The host | When it counts |
| --- | --- |
| A host of the catalog (22b) | in each place where a string counts (above). The catalog holds only hosts that serve an API, never a home page or a page of documents, so a string with such a host is almost always a call. |
| An own host of the repository (below) | in each place where a string counts |
| Any other host | only when the address **reaches a request call** of the same file |

## A request call

A request call is a call whose function, method or type has one of these
names (the last segment of the path, or the name of the method):

| Language | Names |
| --- | --- |
| JavaScript | `fetch`, `$fetch`, `ofetch`, `axios`, `ky`, `got`, `request`, `get`, `post`, `put`, `patch`, `delete`, `head`, each name that starts with `fetch` followed by a capital (`fetchJson`); `new Request`, `new WebSocket`, `new EventSource` |
| Rust | `get`, `post`, `put`, `patch`, `delete`, `head`, `request`, `fetch`, each name that starts with `fetch_` (`fetch_json`), `uri` (the builder of `hyper` and `http`), `base_url`, `Url` (the `Fetch::Url` of the `worker` crate) |
| Go | `Get`, `Post`, `PostForm`, `Head`, `NewRequest`, `NewRequestWithContext`, `Dial`, `DialContext` |

And an option of a client: the property `baseURL`, `baseUrl` or
`base_url` of an object literal that is an argument of a call or of
`new` (JavaScript: `axios.create({ baseURL })`, `new OpenAI({ baseURL })`),
and the field `BaseURL` of a composite literal (Go).

The address **reaches** a request call when the **head** of one argument
of the call is the address. The head of an expression is its address at
the start, by these rules:

| Expression | Its head |
| --- | --- |
| a string that is an address | the address |
| a template string, a format string (`format!`, `format_args!`, `fmt.Sprintf`) | the address of its text before the first substitution; when the text starts with a substitution, the head of that substitution (`{BASE}`, `${BASE}`), or of the first argument (`{}`, `%s`) |
| `a + b` | the head of `a` |
| `a ?? b`, `a \|\| b` (JavaScript), `a.unwrap_or(b)` (Rust) | the head of `b`: the default value |
| a call `f(x, …)`, `new F(x, …)`, a macro `m!(x, …)` | the head of its first argument (`with_query("https://…", …)`, `new URL("https://…")`, `String::from("https://…")`) |
| a method call on a value `v.m(…)` | the head of `v` (`"https://…".to_string()`, `(a ?? b).trim()`) |
| `(e)`, `&e`, `await e`, `e?`, `e as T`, `e!` (TypeScript) | the head of `e` |
| a name | the head of the value of its binding (below) |
| anything else | none |

**A binding** is a `const`, `let`, `var` or `static` with one name (not a
pattern of several names), in the same file: first in the same function,
then at the top of the file (JavaScript: also a top-level `export const`;
Go: a `const` or `var` of the file). The walk follows at most 4 names in a
chain, and each name once, so it is linear and never loops. A name of
another file (an import) has no head.

The reader gives the address with `request: true` when it reaches a
request call, else with `request: false`. Both are facts: the core decides
with the catalog and the own hosts.

## Examples

| Code | Address facts |
| --- | --- |
| `const BASE = "https://api.typeform.com"; … fetch(`${BASE}${path}`)` | `api.typeform.com`, request |
| `let url = format!("https://api.zippopotam.us/us/{zip}"); … Http::get(url, …)` | `api.zippopotam.us`, request |
| `let endpoint = with_query("https://api.agify.io/v1", …); … Http::get(endpoint, …)` | `api.agify.io`, request (the call `with_query` gives the head of its first argument) |
| `client.fetch_json("https://restcountries.com/v3.1/all", …)` | `restcountries.com`, request |
| `http.NewRequest("POST", baseURL+"/email", body)` with `const baseURL = "https://api.postmarkapp.com"` | `api.postmarkapp.com`, request |
| `("https://api.anthropic.com/v1/messages", key, body)` in a `match` | `api.anthropic.com`, not request (a tuple): it still counts, because the catalog names the host |
| `export const SITE_URL = "https://www.acme-shop.dev"` used in `<link>` tags | not request: no box |
| `mailLink("https://www.acme-shop.dev/learn", "Learn")` | not request (`mailLink` is no request name): no box |
| `document.createElementNS("http://www.w3.org/2000/svg", "svg")` | not request; also a host that is not a service (22b) |

# The facts of the readers

Each language reader gives one new list in its `Facts` (03a), and the
Wrangler reader gives two:

```text
Facts       { …, addresses: [AddressFact],                 // js, rust, go, ruby
              routes: [RouteFact], varAddresses: [VarAddressFact] }  // wrangler
AddressFact    { from: StableName, host: string, request: bool,
                 variable: string | null, place: Place }
RouteFact      { mainPath: Path, host: string, place: Place }
VarAddressFact { mainPath: Path, name: string, host: string, place: Place }
```

- `AddressFact.from` is the deepest code part that holds the string: a
  Rust module or crate, a Go package, a JavaScript file, a Ruby file.
  The Ruby forms of the rule are in
  [27e, "Services by address"](/spec/27e-ruby-rails-later.md) (D419), and
  those of Python in [32g](/spec/32g-python-jobs-addresses.md) (D636).
- One fact for each `from`, `host` and `request`, with the lowest line.
  The order: by `from`, then `host`, then `request` (false first), then
  the place.
- `variable` is for the Wrangler variables (below): when the head of an
  argument of a request call is a read of an environment variable with a
  fixed name (the forms of 21a, "VariableFact"), the reader gives a fact
  with `host` empty and `variable` = the name, and `request: true`.
  Else `variable` is null.
- A reader never asks the catalog for an address: the core does. Reason:
  the request rule must also know the own hosts, which only the Wrangler
  reader gives (D78).

## The hosts of the Wrangler routes

The Wrangler reader now reads `route` and `routes` (06a). For each scope
and each route, it takes the host of the pattern:

- a string `"shop.acme.dev/*"`, or an object with `pattern` (with or
  without `zone_name`, `custom_domain`);
- the host is the text before the first `/`, in lowercase;
- a pattern with `*` in its host (`*.acme.dev/*`, `*acme.dev/*`) gives no
  host: the map does not guess the names under it;
- `workers_dev` gives no host: the name of the account is not in the file.

For each host it gives one `RouteFact` with the `main` of the scope (as
`ServedFact`, 19d) and the place of the pattern. A Wrangler file with
no `main` gives none. The entry `Worker routes and custom domains` of 06a
stays only for a route with `*` in its host.

## The addresses of the Wrangler variables

The reader reads the `vars` of each scope. For each variable whose value
is a string that is an address, it gives one `VarAddressFact` with the
`main` of the scope, the name, the host and the place. It keeps nothing
else of the value. A variable whose value is not an address is not read.
The entry `variables and secrets of a Worker` of 06a stays: the map still
does not show the variables.

# The own hosts

An **own host** is a host of a `RouteFact`. The **server** of an own host
is the part that owns its `mainPath`, as the "From" step of the join of
19d: the file part, else the App with the deepest folder at or above it
(`crates/shop-worker/build/index.js` gives `crate:shop-worker`).

A **host above an own host** is a host of which an own host is a
subdomain: when `shop.acme.dev` is an own host, `acme.dev` is above it,
because `shop.acme.dev` ends with `.acme.dev`. Such a host is the site of
the owner of the repository, not an outside service, and it is dropped
with no entry. A sibling (`blog.acme.dev`, `www.acme.dev`) is not
dropped: it can be another program of the same owner, outside the
repository.

# The address join

The core makes the parts and the relations of the addresses after the
catalog join (21a) and before the levels (D306, D307, D308). For each
`AddressFact` with a host:

1. **An own host.** When the host is an own host: one relation from
   `from` to the server, with the fact `address` and `found.name` = the
   host, not exact. No relation when the server is `from`, contains
   `from`, or **uses `from`** through exact relations at any depth (a
   library of the Worker that names the address of the Worker describes
   it; it does not call it). The walk is linear in the relations.
2. **A host above an own host.** Nothing.
3. **A host of the catalog.** The match of 22b gives the target: a
   target `-` gives nothing; else one relation from `from` to the part
   `service:<id>` (the same part as for a package, 21a), with the fact
   `address`, not exact. The part is made when no package made it.
4. **Any other host, with `request: true`.** One relation from `from` to
   the part `web-address:<site>` (below), with the fact `address`, not
   exact.
5. **Any other host, with `request: false`.** Nothing, and no entry.

**The Wrangler variables.** For each `AddressFact` with a `variable`,
the core takes each `VarAddressFact` with that name whose server (the
part that owns its `mainPath`, as above) is `from`, contains `from`, or
is in the same App as `from`, and handles its host by the steps 1 to 4,
from `from`. A variable of another Worker does not count: its `env` is
not the `env` of this code.

**Exact or not.** Each relation of an address is approximate (dashed,
D48): the map found a text in the code, and it does not prove that the
call runs (D308). A relation of the same pair that also has the fact
`package` is exact, by the merge of 02b.

## The web address part

A host that no catalog names is a **web address** (D304). One part for
each **site** of the repository (D306):

- **The site** of a host is its last two labels (`api.nasa.gov`
  gives `nasa.gov`), or its last three labels when the last two are
  in the short list of shared suffixes: `co.uk`, `org.uk`, `ac.uk`,
  `co.jp`, `ne.jp`, `or.jp`, `com.au`, `net.au`, `org.au`, `co.nz`,
  `com.br`, `com.cn`, `co.in`, `co.kr`, `co.za`, `com.mx`, `com.tr`,
  `workers.dev`, `pages.dev`, `vercel.app`, `netlify.app`, `github.io`,
  `herokuapp.com`, `fly.dev`, `onrender.com`, `web.app`, `firebaseapp.com`,
  `appspot.com`, `azurewebsites.net`, `cloudfront.net`, `amazonaws.com`.
  A site with three labels under a hosting suffix is one program of one
  owner (`shop-api.acme.workers.dev` gives `acme.workers.dev`).
- The doubt of D306: the list is short, so a host under a public suffix
  that is not in it (`acme.gov.uk`) gives a site of two labels
  (`gov.uk`). The full public suffix list has about 10 000 rules; the map
  does not carry it. A contributor adds a suffix with a test.

| Field | Web address |
| --- | --- |
| `name` | `web-address:<site>` |
| `kind` | `web-address` |
| `role` | `outside` |
| `form` | `plain` |
| `word` | `web address` |
| `label` | the host when the part has one host; else the site |
| `parent` | null: level 1 |
| `code` | the place of the first fact of the part in the order of the facts |
| `outputs`, `tags`, `entryPoints`, `pages`, `files` | empty |
| `description`, `span` | null |

- `api.nasa.gov` and `images-api.nasa.gov` give one box,
  `nasa.gov`, with two `host` facts. `api.zippopotam.us`
  alone gives the box `api.zippopotam.us`.
- The kind `web-address` belongs to the address join, as `service` to
  the catalog join: no reader may declare it.
- The label can change when a second host comes; the stable name does
  not, so the change view shows a changed label, not a new part.

## The facts of a part

The address join adds to a service (21a) and gives a web address these
facts. In the order of the names of facts (02b), `host` comes after
`vercel-file` and before `package`, the first fact of 21a (D323):

| `name` | Value | From |
| --- | --- | --- |
| `host` | a host | each distinct host of the relations `address` to the part |
| `variable` | a name | a service only: each `VariableFact` (21a) whose place is in a file of the part and whose name matches a prefix of its target (D323) |

- The fact `host` is the first fact of a part (02b): the box shows the
  hosts first.
- A web address has no `variable` and no `variable-by-name`: it has no
  prefix (D323).
- D323 replaces the doubt of D319. A file that calls two services (two
  AI services in one file) gave the key of one on the card of both; now
  each service keeps only the variables with its own prefix
  (`ANTHROPIC_API_KEY` on Anthropic, `OPENAI_API_KEY` on OpenAI), and a
  variable such as `AI_PROVIDER` or `SHOP_REGION` is a fact of no
  service. The same rule holds for each service and database of the
  catalog (21a). A rule by the function can come later.

# What the map did not look for

The request rule finds an address only in the call that sends the request. An
app that gives the address to a function of its own (`send("https://…")`) has
no box for a host that no catalog names. The general entry
`services at an address that the code gives to a function of its own, which sends the request`
says it (D1073).

The general entry `services that the code reaches by an address` of 21a
becomes `services that the code reaches by an address from configuration
or a variable`. The general entry `calls over the network` (D45) becomes
`calls over the network with no fixed address or path in the code`.

The readers add, with a place:

| Text | Reader | Place |
| --- | --- | --- |
| `addresses whose host is not a fixed text` | each language reader | the first such string of each file |

The address join adds no entry for an address with `request: false`: a
link is not a fact that the map missed.

# The tests

- **What an address is** (unit tests of each reader): each row of the
  table "What an address is"; each scheme; a host with a user, a port, in
  capitals; a template with a substitution in the host (the entry); each
  host that is never a service.
- **Where a string does not count**: a comment, a doc comment, JSX text,
  a JSX attribute, an import, a Rust attribute, a Rust test module, a
  `#[test]` function, a Go `_test.go` file, a left-out JavaScript file.
- **The request rule**: each name of each language; each row of the
  table of the head; a chain of 4 names and of 5 (the fifth gives no
  head); a name of another file; two bindings of one name in two
  functions; a binding that loops (`let a = b; let b = a;`).
- **The Wrangler reader**: a route as a string, as an object, with `*`
  (the entry), in an environment, `workers_dev`; a variable that is an
  address, one that is not, one in an environment.
- **The address join, in the core**: the five steps; the guard of step 1
  (a library that the server uses, a part that the server contains); a
  host above an own host; a package and an address of one service give
  one part and one relation with both facts (exact); the site and its
  shared suffixes; the label of one and two hosts; the Wrangler
  variables.
- **The examples** of ticket 26, and the sameness of 02a.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D45, D46 | What the map did not look for |
| D48 | The address join (exact or not) |
| D78 | The facts of the readers |
| D272 | The rules that hold for each address |
| D300 | The introduction |
| D301 | The rules; Where a string does not count |
| D302 | What an address is |
| D303, D305 | The request rule |
| D304 | The web address part |
| D306 | The web address part (the site) |
| D307 | The own hosts; The address join |
| D308 | The address join |
| D309 | The addresses of the Wrangler variables |
| D319 | The facts of a part |

# Related

- [The hosts of the catalog](/spec/22b-hosts.md)
- [The line from a website to its API, and the pages of frameworks](/spec/22c-website-api-pages.md)
- [The card, the pictures and the pages of addresses](/spec/22d-addresses-view.md)
- [Outside services and databases from known packages](/spec/21a-services-databases.md)
- [The website that a Worker serves](/spec/19d-served-website.md)
- [The Wrangler reader](/spec/06a-wrangler-reader.md)
- [Addresses and pages (build ticket)](/build/tickets/26-addresses-and-pages.md)
