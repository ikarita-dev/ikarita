---
type: Spec
title: "ikarita spec 32h — the Python reader: the decisions for the lead, the rows, out of scope and the sources"
description: "The open decisions of the Python reader, each with the recommendation, the choice that the spec has and what would change with the other choice; the proposed rows D610 to D640; what stays out of all three releases and which platforms are not covered; the pages of the official documentation behind each rule with their versions; the public repositories of the measures; and what the author did not verify. The last of eight files on the Python reader. A draft."
tags: [ikarita, spec, python, issue-10]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-24T09:56:24+09:00" }
---

This file is the last of eight files on the Python reader (issue 10). The
releases A, B and C are built (2026-12-24), as 32a to 32g say.

# Decisions for the lead

The owner gave the open decisions to the lead on 2026-12-24. **The lead
accepted each recommendation below on 2026-12-24.** The spec has these
choices. "The other choice" says what it would have changed.

| # | Question | Recommended, and written in the spec | The other choice |
| --- | --- | --- | --- |
| 1 | **The split** (D610) | A, B, C as PHP. Imports alone give a dense map of each public app | Routes in A: a FastAPI app shows its addresses one release earlier, but A gets 5 more slices and comes later |
| 2 | **An `__init__.py` with no code** (D615) | No box; it belongs to its folder. 604 of 750 are such files | A box for each, as `index.ts` (D222): one rule for two languages, but hundreds of empty boxes |
| 3 | **A name that `__init__.py` re-exports** (D622) | The line goes to the file that defines it | The line goes to `__init__.py`: simpler, but in langchain-core 181 of 700 lines end at a file with no code, and "used by" of the true file is false |
| 4 | **Is a docstring a comment for the hash?** (D619) | Yes, all of them, except in a file that uses `__doc__` | Only the docstring of the module and of the class goes: a changed text of an agent tool then gives the quiet line, but a team that deletes the docstrings of its functions gets it in each file |
| 5 | **Imports under `TYPE_CHECKING` and in a function** (D620) | Both count, solid | Dashed for `TYPE_CHECKING`: it says "types only", but the reader of the map must learn a new meaning of a dashed line |
| 6 | **The docstring of the one class of a file** (D618) | It counts when the module has none | Only the module: 101 fewer texts in superset, 58 in netbox |
| 7 | **Scripts with no manifest** (D612) | One App for the highest folder with code, only with no manifest of any language | No App: nanoGPT gives an empty map |
| 8 | **Strings of Django** (D623) | Dashed lines in release A | In release B: in netbox, 270 of 285 relations between models are then missing in A |
| 9 | **Notebooks** (D638) | Parts in release C, outputs never read | Never: a course or a data project stays invisible. In A: one more file format before the first useful map |
| 10 | **A frontend and a backend in two Apps** (D639) | Case 4 for each language, with one server and one owner of the route | Only in one box: React with FastAPI shows two apps with no line |
| 11 | **Vector databases** (D624) | Data parts | `search service`, outside: they then stand far from the other data of the app |
| 12 | **APScheduler and Airflow as jobs** (D635) | Yes, with fixed values | Only Celery beat: nearer to the first text of D206, but a data project shows none of its schedules |
| 13 | **An unknown prefix of a route** (D631) | The route with `…` | No item: only sure addresses, but one setting then hides all routes |

# The rows

Each row is **decided by the lead on 2026-12-24; the owner gave the lead the
decision**. The rows go to [decisions](/decisions.md), with this mark, when
their release is built.

| # | Decision | Where |
| --- | --- | --- |
| D610 | **The Python reader comes in three small releases,** after release C of PHP: A, the structure, the imports, the services and the descriptions; B, routes, templates, commands and MCP tools; C, schedules, addresses, content, notebooks and the calls of the JavaScript. | 32a |
| D611 | **The Apps of Python:** a project with a manifest, a list of packages, a Django project; the deepest App folder owns a file. A `pyproject.toml` with only tools gives no box. | 32a |
| D612 | **A folder of scripts with no manifest of any language is an App.** Beside another language, only a program with `__main__.py`, a web app or an MCP server is one. | 32a |
| D613 | **A Python project that builds Rust code keeps only the files of its module** and has a line to its crate. | 32a |
| D614 | **The word of an App comes from what the code makes** (`FastAPI()`, `Flask()`, `MCPServer()`), not from a dependency alone. | 32a |
| D615 | **An `__init__.py` with no code of its own is no box;** it belongs to its folder. | 32b |
| D616 | **The names of files of Django have words,** and `Django app` is the word of a folder; for FastAPI, Flask and SQLAlchemy the code gives the word. | 32b |
| D617 | **The static folders** are `STATICFILES_DIRS`, `static/` of each Django app, the static folder of Flask and each `StaticFiles` of FastAPI. | 32b |
| D618 | **The description of a file is the docstring of the module, else of its one public class,** with no title line, no licence and no text that only repeats the name. | 32b |
| D619 | **A docstring is a comment for the hash of the code,** except in a file that uses `__doc__`. | 32b |
| D620 | **Each import counts,** also in a function and under `TYPE_CHECKING`, and is exact. | 32c |
| D621 | **The roots of module names** come from the manifest, `src/`, `manage.py` and the App folder. An import from the folder of a script is dashed. | 32c |
| D622 | **The reader follows a re-export** to the file that defines the name, at most 8 steps. | 32c |
| D623 | **The names in strings of Django, SQLAlchemy and Celery give dashed lines,** with the fact `constant`. `INSTALLED_APPS` gives none. | 32c |
| D624 | **The new ecosystem `pypi`,** with the import name as `lib`; an import counts with no manifest; `boto3` has a variant for each service; 16 new targets and the word `experiment tracking`; a vector database is data. | 32d |
| D625 | **AI and data work shows with the parts of each app:** services, vector databases, tags, tools, model files and notebooks. A library for many services has no row. | 32d |
| D626 | **One database engine for each app,** with the steps and the note of D573. The reader looks only at the scheme of an address and keeps nothing else. | 32d |
| D627 | **The variables** also come from the fields of a settings class of pydantic. | 32d |
| D628 | **The parser is `tree-sitter-python` 0.25.0** (MIT), in the parse child: 0.50 MB more in the binary. | 32e |
| D629 | **In a Python file with an error, the facts outside the error nodes count;** `lazy import` and the default of a type parameter are known gaps and no error. | 32e |
| D630 | **A route is an entry point of the file that answers,** with its whole path. | 32f |
| D631 | **The reader follows a prefix to its fixed value;** an unknown prefix is `…`. | 32f |
| D632 | **A template is a page item of the view that renders it.** | 32f |
| D633 | **A command is an entry point `cli`** with the program before it. | 32f |
| D634 | **A tool of an MCP server is an entry point `mcp`.** | 32f |
| D635 | **The schedules of Celery beat, APScheduler and Airflow with fixed values are jobs;** a queue is none. | 32g |
| D636 | **The address rule gets the Python forms.** | 32g |
| D637 | **The content reads get the Python forms;** prompts and model files are content. | 32g |
| D638 | **A notebook is a part;** its outputs are never read and are not in its hash. | 32g |
| D639 | **A website and the one App with routes in its repository get the dashed line of 22c,** in each language. | 32g |
| D640 | **No new `format` of the map data for this reader:** it uses `import`, `constant` and `default-of` (D575). When Python is built before PHP, `default-of` comes with it. | 32c, 32d |

D641 to D649 stay free for the build.

# Out of scope of all three releases

- **Other platforms.** Covered: Django 4.2 and later, Django REST
  framework, FastAPI, Flask 2 and 3, SQLAlchemy, SQLModel, Celery,
  APScheduler 3, Airflow 2 and 3, Click, Typer, Streamlit, Gradio, the MCP
  SDK. **Not covered:** Tornado, Sanic, Litestar, Quart, aiohttp servers,
  Starlette alone, Pyramid, Bottle, Django Ninja, Flask-RESTful,
  Flask-AppBuilder, Wagtail pages, GraphQL schemas, Odoo, Plone, Dash,
  Scrapy, dbt, Prefect, Dagster. They get their box, files, lines, services
  and descriptions, and no routes and no words of their own. The release
  text names them.
- **The name of an AI model** (`model="…"`) as a fact on the card of its
  service. It would help a person to see which model the app uses. It needs
  one rule for all languages, so it is a small release of its own.
- The type of a value; a class that a container gives; signals as lines;
  `sys.path` that the code changes; `entry_points` as plugins.
- SQL tables, migrations and queries (D45).
- A call of a website through `useSWR` or another function that is no request
  name of 22a: a small change of the JavaScript reader, for each language of
  the API.
- The content of templates; Cython (`.pyx`); `.pyi` files; Python inside
  another file (a Dockerfile, YAML).
- Conda (`environment.yml`): a later small change for the list of packages.
- A check with mypy, pyright or another tool: ikarita runs no Python (D59).

# The sources

Read on 2026-12-24. The version is the one that the page shows, or the one
of the package on pypi.org.

| Rule | Page |
| --- | --- |
| `[project]`, scripts, `dynamic`; the normal form of a name; `# /// script`; `[dependency-groups]`; `src/` and flat | `packaging.python.org`: `specifications/pyproject-toml`, `name-normalization`, `inline-script-metadata`, `dependency-groups`, `discussions/src-layout-vs-flat-layout`, `guides/packaging-namespace-packages` |
| The folders of the packages, the names that are left out | setuptools 84.2.1 `userguide/package_discovery`, `declarative_config`; `python-poetry.org/docs/pyproject`; `hatch.pypa.io/latest/config/build`; `maturin.rs/project_layout` |
| A project with no build system; a workspace; `module-root` | `docs.astral.sh/uv/concepts/`: `projects/config`, `projects/workspaces`, `projects/init`, `build-backend` |
| The import system, `from … import`, `lazy`, `import_module`, `TYPE_CHECKING`, the first entry of the path, `pyvenv.cfg`, `__main__.py` | `docs.python.org/3` (**3.15.3**): `reference/import`, `reference/simple_stmts`, `library/importlib`, `library/typing`, `library/sys_path_init`, `library/venv`, `library/__main__` |
| Docstrings; coding line; lazy imports | PEP 257, PEP 263, PEP 810 (final, Python 3.15) |
| Django **6.x** (6.1.4 is the newest) | `docs.djangoproject.com`: `topics/http/urls`, `ref/applications`, `ref/settings`, `ref/models/fields`, `howto/custom-management-commands`, `howto/static-files`, `topics/templates`, `topics/http/shortcuts`, `ref/class-based-views/generic-display`, `topics/migrations`, `topics/auth/customizing`, `topics/tasks` |
| The routers and actions | `django-rest-framework.org/api-guide/routers` (3.18) and `rest_framework/routers.py` |
| FastAPI **0.168** | `fastapi.tiangolo.com`: `tutorial/bigger-applications`, `tutorial/static-files`, `advanced/templates`, `advanced/sub-applications`, `reference/apirouter` |
| Flask **3.1** | `flask.palletsprojects.com/en/stable`: `quickstart`, `blueprints`, `api`, `views`, `cli`; the prefix of a blueprint: `sansio/blueprints.py` |
| Celery **5.7**, APScheduler **3.11**, Airflow **3.4** | `docs.celeryq.dev/en/stable/userguide/periodic-tasks`; `apscheduler.readthedocs.io/en/3.x`; `airflow.apache.org/docs`: `core-concepts/dags`, `authoring-and-scheduling/cron` |
| Click **8.x**, Typer | `click.palletsprojects.com/en/stable/commands-and-groups`; `typer.tiangolo.com/tutorial/commands`, `subcommands/add-typer` |
| SQLAlchemy **2.1**, pydantic settings, Alembic | `docs.sqlalchemy.org`: `core/engines`, `orm/basic_relationships`; `docs.pydantic.dev/latest/concepts/pydantic_settings`; `alembic.sqlalchemy.org/en/latest/tutorial` |
| MCP SDK **2.4**, `FastMCP` renamed | `py.sdk.modelcontextprotocol.io`, its migration guide |
| Streamlit `pages/`; the notebook format; `boto3.client`; `_pb2.py` | `docs.streamlit.io`, `nbformat.readthedocs.io`, `docs.aws.amazon.com/boto3`, `grpc.io` |
| The grammar; the packages and their import names | `crates.io`; `pypi.org` and the wheel of each package |

**The measures** come from shallow clones of public repositories, read as
data with nothing of them started. Imports (32a to 32c): djangoproject.com,
the Wagtail demo, healthchecks, saleor, NetBox, paperless-ngx, the FastAPI
template, open-webui, microblog, Redash, Superset, Flask, httpx, requests,
Radicale, smolagents, langchain-core, NiceGUI, polars, nanoGPT. Apps and
notebooks also: ruff, maturin, mdBook, fastbook, ML-For-Beginners and eight
small ones. The counts come from a scan with the `ast` module of Python and
a first form of the rules, not from the reader. They show the size, not the
exact number.

# Not verified

- **The rules of the left-out folders are not the same in the scan and in
  the spec** (the scan also left out `docs` of djangoproject.com, and kept
  no file that comes back). The worker measures again with the reader.
- `schedule_interval` of Airflow 2, `FastMCP` in version 1 of the MCP SDK
  beyond the migration guide, `url()` of old Django and Flask 2 come from
  general knowledge.
- The import name of `lancedb` was not read from its wheel (over 60 MB),
  nor that of `pyodbc` and `cx-oracle` on Linux.
- The forms of `decouple`, `peewee`, `tortoise-orm`, Gradio `launch`,
  `st.Page`, `safetensors` and `load_dataset`: named from general
  knowledge; the author did not read a rule for each.
- The names of the prefixes of the variables of the 16 new targets are
  conventions, except where the owner of the service documents them.
- The hosts of the new targets (32g) are examples, not checked.
- The parse speed has no idle computer. The binary was measured in a small
  program, not in ikarita. The size of the reader's own code is an estimate.
- No route table was compared with a framework: that is a test of
  release B.
- The PHP rules (31a to 31g) are on their branch and can change in the
  build. When 03a, `constant`, `default-of` or the shared rule of errors
  change there, those texts win over this spec.

# Related

- [The Python reader](/spec/32a-python-reader.md)
- [Decisions](/decisions.md)
- [The catalog](/spec/21b-catalog.md)
