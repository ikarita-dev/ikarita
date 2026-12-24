---
type: Spec
title: "ikarita spec 32e — the Python reader: parser, limits, speed, examples, tests, order of work and risks"
description: "The parser tree-sitter-python with its measures (licence, Rust 1.89, size, speed, new syntax), the rule for a file with an error, the limits, the speed goal, the made-up example repositories of release A (a Django project, a FastAPI app with a frontend, a Flask app, a library, a workspace, scripts with no manifest, Python in a Rust repository, an AI app), the tests, the order of work in slices that each end with a commit, and the risks. The fifth of eight files on the Python reader. Built."
tags: [ikarita, spec, python, issue-10]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-25T03:29:48+09:00" }
---

This file is the fifth of eight files on the Python reader (release A).

# The parser

The reader parses with `tree-sitter` 0.26 (D208) and one more grammar
(D628). Checked on crates.io on 2026-12-24:

| Crate | Version | Licence | Its need |
| --- | --- | --- | --- |
| `tree-sitter-python` | 0.25.0 (2025-09-11), the newest | MIT | `tree-sitter-language` 0.1; `cc` 1.2 to build; no `rust-version` |

**Measured** in a small crate outside the repository, on macOS arm64 (Apple
M5), with `tree-sitter` 0.26.13 of `Cargo.lock` and the release profile of
ikarita:

| Measure | Result |
| --- | --- |
| Build with Rust 1.89.0 | passes |
| C code in the crate | one parser of 3.4 MB and a scanner |
| Growth of the binary | **0.50 MB** (2 552 672 to 3 050 208 bytes), against 1.09 MB for PHP and about 2.1 MB for Ruby |
| Parse speed | 7 302 files (66.7 MB) of public repositories in 3.7 s, the best of 7 runs: about 18 MB in each second, 0.5 ms for a file. The computer had other work (load 15 to 25) |
| Files with an error | **0 of 16 506**, tests included, in 22 public repositories. In ruff, 334 of 1 869 files have one: they are test data with wrong code |
| Python 2 (`print "x"`, `except E, e`, backquotes) | no error: an old repository gets its map |
| New syntax: `match`, `type A = …`, `def f[T]`, `except*`, `except A, B` (3.14), t-strings (3.14), nested f-strings, unpacking in a comprehension (3.15) | no error |
| **Two known gaps** | `lazy import x` (3.15) and the default of a type parameter `class C[T = int]` (3.13) |

**The two gaps** (D629). In both, the error node holds only one small
thing, and the statement around it stays correct: `lazy` stands alone
before a correct `import_statement`; `T =` stands inside the type
parameters. The reader ignores an error node of exactly these two forms,
so the file is not "read in part". The build worker reports both to the
grammar.

## A file with an error

The file stays a part (D229). **The facts outside the error nodes count**
(D629), as D558 for PHP. The author removed one character from each of
760 to 861 files and counted the imports, classes and functions:

| Removed | Facts outside the error nodes | Facts before the first error |
| --- | --- | --- |
| `)` | 76 % | 54 % |
| `(` | 89 % | 63 % |
| `:` | 84 % | 58 % |
| `"` | 78 % | 60 % |

Less than 0.3 % of the facts were not in the correct file. So this rule
gives more true lines and almost no false one. When the root of the tree
is itself an error node, only the facts before the first error count. Each
such file gives the entry `Python files that the map reads only in part`.

# The limits

The limits of 27a apply: 4 MiB and 500 000 tokens for a code file, 60
seconds for a file in the parse child, 10 000 references for a file, 20 000
kept code files. A TOML manifest has the limit of a `Cargo.toml`. The
reader parses in **the parse child** (03e, D229), with the argument
`python`: up to 64 files and 250 000 bytes in a request (D490). It walks the
tree one time, with a cursor and no recursion, into a list of its named
nodes; each rule goes over this list. A file that is not UTF-8 gives no
fact, also with another coding line (PEP 263): the entry of a file read in
part.

NetBox has one file of 6.2 MB, a table of codes. It is over the limit: it
stays a box with no facts, and its entry says so.

# The speed

The goal (D318): 1 000 code files of 5 KB in at most 1 second for the whole
command `ikarita map`. The parse takes about 0.3 s of it. The work is
linear: one parse for each file, one lookup for each imported name, and a
memory for each followed name, so a chain of re-exports is walked once.
The outputs of a notebook cost little more than the read and the hash of
their file: the reader goes over a long string without a look at each byte.
The largest app of the measure has 1 398 kept files.

**Measured** (release build, the computer of the parser measures): the test
of 1 000 files takes 0.62 s for the whole command. saleor (1 017 files on
the map) takes 1.8 s, NetBox 1.2 s, open-webui with its frontend 1.6 s.

**After one walk for each file** (user CPU time, the best of 6 runs in turns
with the build before, load 5 to 6): MoviePilot (3 130 Python files, 42 MB)
2.61 s before and 1.86 s after, saleor 1.04 and 0.85 s, langchain 1.24 and
0.92 s, NetBox 1.20 and 1.00 s, open-webui 2.07 and 1.65 s. Most of what
is left is the parse of tree-sitter.

# The example repositories

All are made up and public, in `testdata/examples/`, in the form of 19e:
`repo/` and `expected/`.

**python-django-shop.** A Django project. `pyproject.toml` in the root
(`name = "shop"`, `django`, `djangorestframework`, `psycopg[binary]`,
`stripe`, `celery[redis]`; `pytest` in a group), `manage.py`;
`config/settings/base.py` and `dev.py` (`from .base import *`; `ENGINE`
PostgreSQL; `STATICFILES_DIRS`), `config/urls.py` (`include("orders.urls")`);
`orders/` (`apps.py`, `models.py` with `ForeignKey("customers.Customer")`
and `settings.AUTH_USER_MODEL`, `views.py`, `urls.py`, `admin.py`,
`tasks.py`, `services/refunds.py` with `stripe`, `migrations/0001_initial.py`,
`tests/test_refunds.py`, `static/orders/cart.js`,
`templates/orders/list.html`, `management/commands/close_orders.py`);
`customers/models.py`; `docs/` as a Django app of `INSTALLED_APPS`.
Expected: one App `python-app:.`, `Django project`, label `shop`, output
`website`; the word `Django app` on three folders and the words of the
files; solid lines from `views.py` to `models.py` and `refunds.py`; dashed
lines to `customers/models.py` and from `config/urls.py`; Stripe,
PostgreSQL and Redis; two static folders; no migration, no test. Its
`package.json` only builds: `assets/` is `browser code` inside the App.

**python-fastapi-desk.** The root has a `pyproject.toml` with only tools
and a workspace. `backend/` has `pyproject.toml`, `app/main.py`
(`FastAPI()`, `mount("/static", …)`), `app/routers/tickets.py`,
`app/core/config.py` (`BaseSettings`, `DATABASE_URL: PostgresDsn`),
`app/models.py` (`SQLModel`, `list["Item"]`), `app/crud.py`, and an import
inside a function. `frontend/` is a Vite website. Expected: two Apps and no
root App; `FastAPI router`; `database models`; PostgreSQL; the variable
`DATABASE_URL`.

**python-flask-notes.** Only `requirements.txt` and `notes.py`:
`app/__init__.py` with `create_app` and a docstring that holds
`Flask(__name__)`, `app/main/__init__.py` with a `Blueprint` and `from
app.main import routes`, `app/models.py` (`db.Model`), `config.py` with
`os.environ.get("DATABASE_URL", "sqlite:///notes.db")`, `static/`.
Expected: `Flask app`; both `__init__.py` are boxes; SQLite with the note
of a default.

**python-library.** `src/parcel/` with a quiet `__init__.py` that repeats
names from `client.py` and `_models.py`, `TYPE_CHECKING`, a star import with
`__all__`, `_version.py` that is not in the tree, `cli.py` and
`[project.scripts]`, a `.pyi`, docstrings with a line of `~`. Expected:
`command-line program`; no box for `__init__.py`; the lines go to
`client.py`.

**python-workspace.** uv: `packages/money`, `packages/tax` (needs `money`),
`apps/admin`; a namespace package `acme.money` and `acme.tax`; the root
keeps no file. Expected: three Apps, two `package-dependency` lines, solid
lines between files of two Apps.

**python-scripts.** No manifest: `train.py`, `model.py`,
`data/words/prepare.py` that imports a file beside it, a script with `#
/// script` and `import wandb`. Expected: `Python scripts`; one dashed
line; Weights & Biases.

**python-in-rust.** A crate with `pyproject.toml` (maturin,
`python-source = "python"`), `python/quick/__init__.py` and `_quick.pyi`;
a crate with test data that holds a `pyproject.toml`; `tools/gen.py`.
Expected: the crate and one Python App; two entries of loose files; no App
for the test data.

**python-ai-agent.** `anthropic`, `langchain-openai`, `qdrant-client`,
`boto3.client("s3")`, `from_pretrained("acme/tiny-reader")`, a tool in
`tools/search.py` that comes back, `MCPServer`. Expected: `MCP server`; the
boxes of 32d; no box for LangChain.

**python-read-in-part**: a file with a real error, the two gaps, Python 2,
and generated files. **services-python**: one small App for each step of the
engine, `sqlite3` with no manifest, and the forms of the variables. No
expected file holds a value of a secret. The other cases of 32b and 32c are
unit tests of the reader.

# The tests

- **Apps:** each step and each word; a tools-only manifest; a module with
  the name `setup.py`; a manifest that cannot be read; `dynamic`.
- **Kept and left out:** each row of 32b; `utils` and `tasks` stay; a file
  that an import brings back; a virtual environment with another name.
- **Imports:** each form, each root, each step of a name; a cycle of
  re-exports; a chain of 9 steps; `x.py` beside `x/`; a relative import that
  leaves the package. A property test: the order of the files changes no
  fact.
- **Descriptions and the hash:** each step; an import with `ikarita
  describe --import`, then the removal of each docstring: no quiet line; a
  file with `__doc__`; `pass`; a coding line.
- **Services:** each row has a `lib`; the step of each engine; a default
  address with a password, which must be in no output.
- **The parse child**, **sameness** (02a) and the **speed**: a new test of
  1 000 files in one Django project, alone in `tests/speed.rs` (D495, D800).
- **Public repositories** (read only, never in the repository): one Django
  app, one FastAPI app, one Flask app, one library, one folder of scripts.
  The worker reports the Apps, the lines, the parts with no description and
  the time, and looks at the map as a person: is it their app?

# The order of work

Release A, on a branch from `development` after release C of PHP. Each
slice ends with a commit and with `cargo xtask ci` that passes. The tests
of a slice are in the same commit.

| # | Slice | It is done when |
| --- | --- | --- |
| 1 | **The grammar.** The crate `ikarita-reader-python`, the parse child with the argument `python` | The binary is measured. Stop and report when it grows by more than 0.8 MB |
| 2 | **The parse.** Imports, top-level names, docstrings, calls and strings of a file; the limits; the two gaps; a file with an error | The unit tests of each form pass |
| 3 | **The Apps.** The manifests, the six steps, the words, the tags; `Python` leaves the table of the core | `python-workspace`, `python-scripts` and `python-in-rust` show the right Apps |
| 4 | **The parts.** Kept and left out, `__init__.py`, the words, the static folders | The parts of the first three examples are right |
| 5 | **The imports.** The roots, the re-exports, the packages of the repository | the unit tests of the search and `python-library` have their lines |
| 6 | **The descriptions and the hash** | The unit tests of the texts and of the hash pass |
| — | **Checkpoint: pictures** in ink, at desktop width and at 390 px, of `python-django-shop`, one public Django app, one public FastAPI app and one public library | The lead looks at them: "Do I recognise the app, and do I see what a change of a model can break?" |
| 7 | **The names in strings** | `python-django-shop` has its dashed lines |
| 8 | **The services.** The rows of `pypi`, the new targets, the engine, the variables | `services-python` and `python-ai-agent` pass |
| 9 | **The end.** The speed test, the skill, the README, the CHANGELOG, the guide, the committed map of ikarita, the rows of 02b, 03a, 16d, 21b and 28a | All tests pass, also in the three browser engines |

Release B has the slices FastAPI and Flask routes; Django and its API
routes; templates; commands and MCP tools. Release C has jobs; addresses;
content folders; notebooks; the calls of the JavaScript.

# Size

- **The binary:** 1.3 MB more in all (19 308 800 to 20 623 808 bytes, the
  release build on macOS arm64): 0.50 MB for the grammar and 0.8 MB for the
  code of the reader and the rows of the catalog.
- **The page:** no new fact and no new word of the script in release A,
  because the reader gives its words. The limit of D162 holds.

# The risks

| Risk | What reduces it |
| --- | --- |
| **Too many lines:** saleor has 10 051 | The folder map shows one line for each pair of folders (20a). The checkpoint shows a real app before the rest of the work |
| **A wrong root** gives missing lines, and the map looks empty | The entry for a module that the repository does not hold; the test on public apps counts the imports that find no file |
| **The files that set `sys.path`** | The roots cover `src/`, `manage.py` and the folder of the script; the rest is named in the entry |
| **The engine is only a default** | One engine, with a note (D573) |
| **A name of an import that two packages have** (`slack`, `github`) | A file of the repository wins, then the declared package |
| **A folder name that hides code** (`docs`, `tools`) | It comes back by an import or by `INSTALLED_APPS` |
| **The grammar is one year old** | D629 keeps the facts of the rest of the file. The gaps are two today |

# Related

- [The Apps](/spec/32a-python-reader.md), [inside](/spec/32b-python-inside.md), [relations](/spec/32c-python-relations.md), [services](/spec/32d-python-services.md)
- [The examples of Ruby](/spec/27d-ruby-examples.md)
- [The parse child](/spec/03e-command-runner.md)
