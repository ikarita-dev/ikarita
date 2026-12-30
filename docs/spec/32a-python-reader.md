---
type: Spec
title: "ikarita spec 32a — the Python reader: releases, files, Apps, words"
description: "How the Python reader of issue 10 finds its files and its Apps (a project with a pyproject.toml, a setup.py or a requirements.txt, a Django project, a folder of scripts with no manifest), what happens in a repository of another language, the label, the word, the outputs and the tags of an App, and the split into three small releases with the measures behind it. The first of eight files on the Python reader. Release A is built."
tags: [ikarita, spec, python, issue-10]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-30T09:25:27+09:00" }
---

This file is the first of eight files on the Python reader (issue 10).
The owner gave the open decisions of this reader to the lead on 2026-12-24,
and the lead decided them on the same day. The rows D610 to D640 are in 32h;
those of release A go to [decisions](/decisions.md) with its build.

| File | What it specifies | Release |
| --- | --- | --- |
| `32a` (this file) | The releases, the files, the Apps, the label, the word, the outputs, the tags | A |
| [32b](/spec/32b-python-inside.md) | Folders and files, `__init__.py`, what is left out, the static folder, the descriptions, the hash of the code | A |
| [32c](/spec/32c-python-relations.md) | Imports, re-exports, names in strings, the packages of the repository | A |
| [32d](/spec/32d-python-services.md) | Services, AI and data work, the database engine, variables, the new rows of the catalog | A |
| [32e](/spec/32e-python-examples.md) | The parser, the limits, the speed, the examples, the tests, the order of work, the risks | A |
| [32f](/spec/32f-python-routes-commands.md) | Routes, templates, commands, MCP tools | B |
| [32g](/spec/32g-python-jobs-addresses.md) | Jobs, addresses, content folders, notebooks, the calls of the JavaScript | C |
| [32h](/spec/32h-python-decisions.md) | The decisions for the lead, the rows, out of scope, the sources, what is not verified | all |

**The goal.** A person opens the map of a Django, FastAPI or Flask app, of
a library or of a folder of scripts, and recognises it: its packages, what
each file does, which file uses which, the database, the AI service, and
what breaks when a model changes. Today a `.py` file is only counted in
`Languages that the map cannot read` (D209).

# The releases

Three small releases (D610), after the three releases of PHP (31a). Each
one is useful alone.

| Release | What the person gets | Questions of the brief |
| --- | --- | --- |
| **A** | One box for each app. Its folders and files, with the words of the framework. The description of each part. A line for each import, and for each model that Django names in a string. The services, the AI services, the database engine, the static folder. | 1, 2, 3, 4 |
| **B** | What a user can reach: each route on the function that answers it, each template that a view renders, each command, each MCP tool. | 2, 4 |
| **C** | What runs with no user (the declared schedules), the services that the code reaches by an address, the content folders with `shown at`, the notebooks, and the line from the JavaScript to the route. | 1, 2, 4 |

**Why this split.** The author measured 20 public repositories (32h, "The
sources"). Imports alone already give a dense map, so release A needs
nothing from B:

| Public app | Kept files | Lines between files |
| --- | --- | --- |
| A large Django app (saleor) | 1 144 | 10 051 |
| A Django app (healthchecks) | 228 | 404 |
| A FastAPI app (open-webui) | 292 | 2 207 |
| The FastAPI template | 19 | 41 |
| A small Flask app (microblog) | 23 | 44 |
| A library (langchain-core) | 187 | 762 |

This differs from Ruby, where `require` names no file of an app (D403).
Routes come second, because a FastAPI app can have 800 of them: they need
their own tests.

# Rules for the whole reader

- The reader identifier is `python`. It comes after `php` in the reader
  order.
- It reads only the files of the list of the core (03a). It runs no
  command: no `python`, `pip`, `uv`, `poetry` or `manage.py` (D59). **It
  never runs code of the repository.** `setup.py` and the settings of
  Django are code: the reader reads only their fixed texts from the tree.
- It never opens a `.env` file, except `.env.example`, from which it takes
  only the name of the database engine (32d, as D573). It never reads a
  lock file (`uv.lock`, `poetry.lock`, `Pipfile.lock`, `pylock.toml`).
- **The code files** are the files with the extension `py`, in lowercase,
  and `pyw`. A `.pyi` file holds only types and is no code file. From
  release C a notebook (`.ipynb`) is a code file too (32g).
- The core removes `Python` from its table of languages that no reader
  reads, and from release C also `Jupyter notebook`.
- The reader is a new crate, `ikarita-reader-python`. It needs a first
  publish by hand (16b, "A new crate").

**Recognising files** (03a): the list has a code file or one of the
manifests below, outside a skipped path.

# The files that the reader reads as data

| File | What the reader takes |
| --- | --- |
| `pyproject.toml` | `[project]` (PEP 621): `name`, `description`, `dependencies`, `optional-dependencies`, `scripts`, `gui-scripts`, `dynamic`; `[tool.poetry]`: the same facts, `packages`; `[build-system]`; `[tool.uv.workspace]`, `[tool.uv] package`; the folders of the packages (32c, "The roots") |
| `setup.cfg` | `[metadata]` `name`, `description`; `[options]` `install_requires`, `package_dir`; `console_scripts` |
| `setup.py` | the fixed texts in the arguments of the call `setup(…)`: `name`, `description`, `install_requires`, `package_dir`, `entry_points`; a name with one fixed value in the file counts |
| `requirements.txt`, the files that it names with `-r`, `Pipfile` | the names of the packages, their extras and versions |
| `# /// script` in a code file (inline script metadata) | its `dependencies` |
| `manage.py` | the fixed text of `DJANGO_SETTINGS_MODULE`, or an import of `django.core.management` |
| `.env.example` | one word: the name of the database engine (32d) |

- TOML goes through `toml_edit`, which three readers already use (16d).
- When `dynamic` has `dependencies`, the reader takes the
  `requirements.txt` in the same folder. NetBox is such an app.
- **A manifest that cannot be read** does not stop the tool (as D228): it
  gives no App by itself, and the entry `Python manifests that cannot be
  read`, with the place. A template of a project
  (`{{cookiecutter.x}}/pyproject.toml`) is in a left-out folder (32b).

# The Apps

An App is a unit that runs or is built (D204). A folder has at most one
Python App. A code file belongs to the Python App with the deepest App
folder that contains it (D611). The reader finds the Apps in this order;
each step sees only the folders that the steps before did not take.

1. **A project:** a folder with a `pyproject.toml` that has `[project]`,
   `[tool.poetry]` or `[build-system]`.
2. **An older project:** a folder with a `setup.cfg` that has
   `[metadata]`, or with a `setup.py` that imports `setup` from
   `setuptools` or `distutils` and calls it at the top level.
3. **A list of packages:** a folder with a `requirements.txt` or a
   `Pipfile`, when no folder of step 1 or 2 is at or above it.
4. **A Django project with no manifest:** a folder whose `manage.py` has
   `DJANGO_SETTINGS_MODULE` or imports `django.core.management`, with no folder of steps 1 to 3 at or above it.
5. **Scripts:** with no manifest **of any language** at or above it, the
   highest folder that directly holds a code file (D612).
6. **A program beside another language:** below a manifest of another
   language only, the highest folder that directly holds a `__main__.py`,
   or a file that makes a web app or an MCP server ("The word", below).

- **An App needs one kept code file** (32b). A project that keeps none,
  for example the root of a workspace, is no App.
- **A `pyproject.toml` with only tools gives no box** (D611): `[tool.ruff]`,
  `[dependency-groups]` and `[tool.uv.workspace]` are no unit that runs. The
  reader then goes on as if the file were not there. The root of the
  FastAPI template is such a file, and its App is `backend/`.
- **`setup.py` needs its call.** Two of the 20 public apps have a module
  with the name `setup.py` in the middle of the app. It is code.
- **A Django project below a manifest** is the App of the manifest: NetBox
  has its `pyproject.toml` in the root and its `manage.py` in `netbox/`.
  When a manifest of step 3 is above two `manage.py`, each one gives its
  own App.
- **A workspace of uv, or a monorepo:** each member is an App, and the root
  is one only when it keeps a file of its own. The reader does not need
  the list `members`: each project with code is an App by step 1.
- **A manifest in a left-out folder** (32b: tests, examples, documents,
  templates) gives no App.
- **Step 5 is for a repository of scripts**, which is common in AI and
  data work. nanoGPT has 15 files and no manifest: with no step 5 its map
  would be empty.
- **A code file of no App** is loose: the entry `Python files outside a
  Python project`, one for each folder of the root, at its first file.

## Python inside a Rust or a JavaScript repository

| Repository | The map |
| --- | --- |
| A Rust crate with `tools/x.py` | no box; the entry of loose files |
| A Python project that builds Rust code: `build-backend = "maturin"`, or `setuptools-rust` in `requires` | an App with the Python files of the module only: `tool.maturin.python-source`, else `python/`, `src/` or the folder with the name of the module. With no such file, no App: the Rust crate is already a box. ruff is such a case |
| Such a project and its crate | two boxes with no line (D661). Another Python file of that repository is in the entry of loose files |
| `pyproject.toml` inside a crate, with no maturin | no App: the nearest manifest above it is a `Cargo.toml` with `[package]`, so it is data of the crate. ruff has 36 such files of test data. A crate in the root folder does not count: a Python app can stand beside it |
| `backend/` in Python and `frontend/` in JavaScript | two Apps, side by side |
| A `package.json` in the folder of a Python App whose scripts only build browser code | its files are inside the Python App, as D423 (the reader gives the App in `hosts`). The browser code is in `assets`, `static_src`, `static/src`, `static/js` or `client`; `vite`, `mix` and `encore` count as build tools (D665). Another package, for example one with only a linter, changes nothing |
| A `package.json` there with its own website | a part inside the App (D440) |

The functions that a crate gives to Python (`#[pyfunction]`) are no lines:
a compiled module has no file. A line between the two Apps needs the name
of the crate, which only the Rust reader knows: a later release can join
the two in the core, as the served folder of 19d.

# The fields of an App

| Field | Value |
| --- | --- |
| kind | `python-app` |
| role | `app` |
| stable name | `python-app:<App folder>`: `python-app:.`, `python-app:backend` |
| label | the `name` of its manifest, as written (`paperless-ngx`), except `app` and `project`, which say nothing: the FastAPI template has `app` in `backend/`. Else the name of the App folder, `.` for the root (D426, D427) |
| parent | none |
| `code` | the manifest; with none, `manage.py` or the first kept file; line null |
| `folder` | the App folder |
| `ownFiles` | the manifests and lock files, `manage.py`, `alembic.ini`, `.python-version`, and the left-out configuration files directly in the App folder |

**A package** is an App with a `[build-system]`, a `setup.py` or a
`setup.cfg`, and without `package = false` (uv) or `package-mode = false`
(Poetry). uv uses the same sign: without a build system, it does not
install the project itself.

# The word, the outputs and the tags

The first row that is true gives the word (D32, D204, D614). "Makes X"
means: a kept file calls `X(…)`, and the name `X` comes from an import of
that framework. A dependency alone is not enough: a library can name
FastAPI for one adapter.

| Sign | Word | Output |
| --- | --- | --- |
| a `manage.py` with `DJANGO_SETTINGS_MODULE` or an import of `django.core.management` in the App | `Django project` | `website` |
| makes `FastAPI` | `FastAPI app` | `website` |
| makes `Flask` | `Flask app` | `website` |
| makes `FastMCP` or `MCPServer` (packages `mcp`, `fastmcp`) | `MCP server` | `binary` |
| imports `streamlit`, and is no package | `Streamlit app` | `website` |
| calls `launch` of a `Blocks` or `Interface` of `gradio`, and is no package | `Gradio app` | `website` |
| makes a `DAG` or uses `@dag` of `airflow` | `Airflow project` | `binary` |
| a package with `scripts` | `command-line program` | `binary` |
| a package | `Python package` | `library` |
| step 5 of the Apps | `Python scripts` | `binary` |
| else | `Python program` | `binary` |

- A call inside a docstring or a comment does not count. Flask itself has
  `app = Flask(__name__)` in several docstrings: it stays a `Python package`.
- A package that is also a web app (open-webui) gets the word of the web
  app, and both outputs when it has `scripts`.
- `FastAPI` comes before `Flask`, and a web app before an MCP server: the
  first is what a person opens. The tags name the others.

**The tags** are the names of this fixed list that the App declares or
imports: `django`, `djangorestframework`, `wagtail`, `fastapi`, `flask`,
`starlette`, `celery`, `sqlalchemy`, `sqlmodel`, `pydantic`, `click`,
`typer`, `mcp`, `fastmcp`, `streamlit`, `gradio`, `langchain`,
`langgraph`, `litellm`, `transformers`, `torch`, `tensorflow`,
`scikit-learn`, `pandas`, `apache-airflow`. The last ones say what kind of
AI or data work the app does.

# The entries

| Text | One entry for |
| --- | --- |
| `Python files outside a Python project` | each folder of the root with loose files: the first file |
| `Python files that the map reads only in part` | each file |
| `Python files with references over the limit of the map` | each file |
| `Python manifests that cannot be read` | each file |

The entries of the relations are in 32c, 32d, 32f and 32g.

# Sameness

The same tree gives the same facts (D69, D72). No fact depends on a
virtual environment, on a lock file or on the version of Python.

# Related

- [Inside an App](/spec/32b-python-inside.md), [the relations](/spec/32c-python-relations.md)
- [The decisions](/spec/32h-python-decisions.md)
- [The Ruby reader](/spec/27a-ruby-reader.md), and the PHP reader (31a to 31g, on its branch)
