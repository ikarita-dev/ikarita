---
type: Spec
title: "ikarita spec 32b — the Python reader: the parts inside an App and their descriptions"
description: "How the Python reader makes the folder and file parts of a Python App, when an __init__.py is a box and when it belongs to its folder, the words of the files and folders of Django and of the routers of FastAPI and Flask, what it leaves out (tests, migrations, virtual environments, generated code), the static folders, where a description comes from (the docstring of the module, else of its one class, with no title line and no licence), and why the docstrings are out of the hash of the code. The second of eight files on the Python reader. Built."
tags: [ikarita, spec, python, issue-10]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-24T07:58:24+09:00" }
---

This file is the second of eight files on the Python reader (release A).
[32a](/spec/32a-python-reader.md) gives the words "App", "App folder" and
"code file".

# Folders and files

Each kept code file is a part, except a quiet `__init__.py` (below). Each
folder between the App folder and a kept file is a part (D205, D222).

| Field | Folder | File |
| --- | --- | --- |
| kind | `python-folder` | `python-file` |
| role | `inside` | `inside` |
| word | `folder`, or a word below | `Python file`, or a word below |
| stable name | `python-folder:<path>` | `python-file:<path>` |
| label | the name of the folder | the name of the file, with `.py` |
| parent | the folder that contains it, else the App | the same |
| `code` | its `__init__.py`, else its first kept file in byte order; line null | the file, line null |

- **A class and a function are no parts.** A module is the unit that
  Python imports.
- **`src/` is a true folder** and stays a box (D222). A folder with no
  `__init__.py` (a namespace package) is a folder as each other one.
- `__main__.py` is a file part: `python -m <package>` starts it.

## The file `__init__.py` (D615)

In the 20 public repositories of the measure, the kept folders have 750
files `__init__.py`:

| Content | Files | On the map |
| --- | --- | --- |
| empty, or only a docstring | 417 | no box |
| only imports, `__all__`, `if TYPE_CHECKING` and names such as `__version__` | 187 | no box |
| other code: a class, a function, a value, a call | 146 | a box `__init__.py` |

- **With no box**, the file belongs to its folder part (`ownFiles`), so a
  change of it marks the folder as changed. Its imports give no line: they
  only give names a shorter address, and 32c follows them to the true file.
- **With code**, it is a file part in its folder. The app factory of Flask
  (`app/__init__.py` with `create_app`) is such a file, and 12 of the 23
  files of a small Flask app import it.
- This differs from `index.ts` (D222), which is always a box. An
  `index.ts` is there because somebody wrote it; Python needs the empty
  file in each regular package. A map with 400 empty boxes hides the app.

# The words of files and folders

The word says the kind of the part, never what it does (D52, D616).

**Django.** In a `Django project`, these names have a word, as a file
(`models.py`) or as a folder with the same name (`models/`), directly in a
Django app or in the package of the settings:

| Name | Word | Name | Word |
| --- | --- | --- | --- |
| `models` | `Django models` | `forms` | `Django forms` |
| `views` | `Django views` | `signals` | `Django signals` |
| `urls` | `Django URLs` | `templatetags` | `template tags` |
| `admin` | `Django admin` | `management/commands` | `Django commands` |
| `settings` | `Django settings` | `serializers`, with `rest_framework` | `API serializers` |
| `middleware` | `Django middleware` | `tasks`, with `celery` | `Celery tasks` |

**A Django app** is a folder that `INSTALLED_APPS` names by a fixed text
(`"shop.orders"`, `"shop.orders.apps.OrdersConfig"`), or that holds
`apps.py` or `models`. Its word is `Django app`. This word is the first
thing that a Django developer looks for.

**FastAPI and Flask** have no fixed names of files. The code says it:

| The file | Word |
| --- | --- |
| makes an `APIRouter` and no `FastAPI` | `FastAPI router` |
| makes a `Blueprint` | `Flask blueprint` |
| has a class whose base is `DeclarativeBase`, a base that `declarative_base()` made, `db.Model`, or `SQLModel` with `table=True`; in the same file or by one import | `database models` |

# What is left out

The App keeps each code file of its folder that no row below names. A
left-out file is no box and gives no relation. The quiet line counts each
reason (D203). "Directly" means directly in the App folder.

| Reason | Folders and files |
| --- | --- |
| third-party code | a folder with a `pyvenv.cfg`; `.venv`, `venv`, `env` with `lib/` or `Lib/` in it; `site-packages`, `node_modules`, `_vendor`, `vendor`, `__pycache__`; a name that starts with `.` (03a) |
| tests | `test`, `tests`, `unit_test`, `unit_tests`, `testdata`, `fixtures`, a folder that starts with `test-`; `test_*.py`, `*_test.py`, `test.py`, `tests.py`, `conftest.py` |
| examples | `example`, `examples`, `sample`, `samples` |
| examples (the word of the quiet line, also for documents) | `doc`, `docs`, `documentation` |
| scripts | the folder `migrations`; the folder `versions` beside an `env.py`, and that `env.py` (Alembic); `scripts`, `script`, `bin`, `tools`, `ci`, `benchmark`, `benchmarks`, directly |
| configuration | the `setup.py` of step 2 of 32a; `noxfile.py`, `toxfile.py`, `fabfile.py`, `dodo.py`, `pavement.py`, `conanfile.py`, `hatch_build.py`, `gunicorn.conf.py`, directly; `manage.py`, `wsgi.py` and `asgi.py` of a Django project |
| generated | `*_pb2.py`, `*_pb2_grpc.py`; `_version.py`; one of the first 5 lines holds `@generated`, `DO NOT EDIT` or `Do not edit` |
| built | `build`, `dist`, directly |
| templates of a project | `templates` and `cookiecutter` with `{{` in a path below them |

- **A left-out file comes back** when a kept file imports it (32c), also
  through other such files, except a test, a generated file, third-party
  code and a migration that Django wrote (`0001_initial.py`). Another file
  in `migrations/` comes back: paperless-ngx keeps its own steps there
  (D664). An agent app with `tools/search.py` keeps it, because the app
  imports it. So does `ab_test.py`, a model of an A/B test.
- **A folder that `INSTALLED_APPS` names comes back** too. The site of
  Django has an app with the name `docs`.
- **`utils`, `tasks` and `python` are kept.** setuptools leaves them out
  of a package, but in an app they are code.
- **Migrations are left out** (as Ruby and PHP): Django writes them from
  the models, and saleor has 1 450. The model is on the map.
- **`settings.py` and `urls.py` are kept.** They are modules of the app:
  the settings own the variables and the database, and the URLs show which
  views belong together.
- **Templates** (`templates/`, `*.html`, `*.jinja2`) are no code. They are
  files of the deepest part that contains them (as 27b), and become items
  of the views in release B.
- **A stub `x.pyi`** beside `x.py` gives nothing. A `.pyi` with no `.py`
  describes a compiled module: an import of it gives no line and no entry.

# The static folders

The rules of 28a apply (D617): one box for each folder, inside the App,
with `files`, `folders` and `served-at`.

| App | Static folder | `served-at` |
| --- | --- | --- |
| `Django project` | each folder of `STATICFILES_DIRS` whose path is fixed (`BASE_DIR / "static"`, `os.path.join(PROJECT_DIR, "static")`); the folder `static/` directly in each Django app | `STATIC_URL` when fixed, else `/static/` |
| `Flask app` | `static_folder` of `Flask(…)` when fixed, else `static/` beside the file that calls it; `static_folder` of a `Blueprint` | `/static`; for a blueprint, its `url_prefix` before it |
| `FastAPI app` | `directory` of `app.mount("/static", StaticFiles(directory="static"))` | the path of `mount` |

- `STATIC_ROOT` holds what `collectstatic` copies: it is built. `MEDIA_ROOT`
  holds files of the users. Neither is a static folder.
- A folder that a package of the repository builds (`frontend/dist`) and
  that is not in the tree gives nothing.
- **How a path is read:** from the folder of the file for `__file__`,
  `Path(__file__).resolve().parent` and `os.path.dirname(…)`; with `/`,
  `os.path.join` and `joinpath` of fixed texts; through at most 4 names of
  the same file (as 28a); a plain text starts at the App folder. The entry
  `a static folder that a configuration of the framework moves` (28a)
  covers each other form.

# Descriptions

The text of a part comes first from its entry in
`docs/ikarita/descriptions/` (29a). This section says which **existing**
texts of the code count when there is no entry, and what `ikarita describe
--import` copies.

| Part | Text of the manifest | Doc comment |
| --- | --- | --- |
| App with a manifest | `description`, but not a text of a template (`Add your description here`, the default of `uv init`) | the docstring of the `__init__.py` of its one top package |
| App with no manifest | none | the docstring of its `app.py`, `main.py` or `__main__.py`, directly |
| folder | none | the docstring of its `__init__.py` (PEP 257 says that it documents the package) |
| file | none | below |

**The description of a file** (D618):

1. **The docstring of the module:** the first statement of the file, when
   it is a string literal. A string with `f` or `b` is no docstring. Comments
   above it do not count.
2. Else, when the file has exactly one top-level class with a name that
   does not start with `_`, and this class is at least half of the code of
   the file, the docstring of this class (D667). With two classes, or with
   one small class beside other code, there is no answer: `Formats a log
   line as JSON.` would be false for a file of settings.
3. The indentation goes as `inspect.cleandoc` does it.
4. **A title goes:** a first paragraph that is one line with a line of
   `=`, `-` or `~` below it, or that only repeats the name of the module
   (below). The next paragraph is then the text.
5. The text stops at the first section of a known form: `Args:`,
   `Returns:`, `Attributes:`, `Example:`, `Parameters` with a line below
   it, `:param`, `>>>`, `.. `. `` :class:`X` `` gives `X`.
6. **These texts are no description:** an empty text; a text whose first
   paragraph holds `copyright`, `SPDX` or `licensed under`; a coding line.
   A paragraph that starts with `NOTE:`, `WARNING:`, `TODO:`, `FIXME:` or
   `DEPRECATED:` goes, and the next one is the text.

**A text that only repeats the name is no description** (as D563): after
the removal of case, spaces, `_`, `.` and a last `s`, it is equal to the
name of the file, to its dotted name or to `<folder> <file>`, alone or
with one of `module`, `package`, `classes`, `functions`, `utilities`,
`for`, `the`. 21 files of LangChain have such a text (`Chat loaders.` in
`chat_loaders.py`).

**Why step 4.** In `requests`, 15 of 17 docstrings start with
`requests.auth` and a line of `~`. The true text is the next paragraph:
`This module contains the authentication handlers for Requests.`

**How often a text exists** (files that are no `__init__.py`):

| Repository | With a docstring of the module | More from step 2 |
| --- | --- | --- |
| langchain-core | 160 of 165 | 0 |
| superset | 576 of 1 179 | 101 |
| open-webui | 104 of 284 | 11 |
| netbox | 11 of 654 | 58 |
| healthchecks | 3 of 179 | 2 |
| microblog | 0 of 18 | 0 |

Apps have few texts, so `ikarita describe` matters more than each rule
here. A `#` comment at the top is no description: in Python it mostly holds
a licence, and Python does not give it as `__doc__`. With no text, the map
says "no description in the code" (D52).

**Nothing else is special for Python.** The skill tells no agent to write
a docstring (D591). In the skill, the sentence about the languages that
the map does not read goes, because Python was the last one.

# The hash of the code

An entry holds the hash of the code that its text describes. The hash
leaves out comments (29a, D595). **Is a docstring a comment?** Python says
no: it is a value that a program can read. The choice for ikarita is yes
(D619):

| In the file | In the hash |
| --- | --- |
| each `comment` node | out |
| **the docstring of the module, of a class and of a function** (the same test as step 1 above) | **out** |
| the docstrings of a file that uses the name `__doc__` in its code | in: this file prints or reads its text (`argparse(description=__doc__)`) |
| any other string, also one that stands alone later in the body | in |
| `#!`, the coding line, `# type:`, `# pyright:`, `# mypy:`, `# cython:`, `# /// script` … `# ///` | in: a tool of the language reads them |
| `# noqa`, `# pragma: no cover`, `# fmt: off` | out: they change no program |

**The reasons.**

1. The rule of D595 has one purpose: a team runs `ikarita describe
   --import`, deletes the old texts, and no card says that the code
   changed. In Python these texts are the docstrings. With docstrings in
   the hash, each file of such a team would get the quiet line.
2. The other languages do the same: `///` of Rust goes, also when a derive
   makes the help of a command from it.
3. **The cost:** FastAPI, Click, LangChain and MCP send the docstring of a
   function to a user or to a model. A change of only such a text gives no
   quiet line. The part still shows as changed in the change view, because
   that compares the files.

- A body with only a docstring (`class Closed(Exception): """…"""`) needs
  a `pass` when the text goes. A `pass` that is the only statement of a
  body is therefore out of the hash as well.
- A file with an error node keeps the hash of its bytes (29a), as does a
  file that is not UTF-8.
- `__init__.py` in its folder part follows the same rules.

# Related

- [The Apps](/spec/32a-python-reader.md), [the relations](/spec/32c-python-relations.md)
- [Content and static folders](/spec/28a-content-and-static-folders.md)
- [The description file](/spec/29a-description-file.md)
