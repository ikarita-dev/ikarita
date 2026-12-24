---
type: Spec
title: "ikarita spec 32c — the Python reader: imports, re-exports and names in strings"
description: "Which relations the Python reader gives: an import that the rules of the language resolve to a file of the repository (exact), also in a function, under TYPE_CHECKING and with importlib; how a name that an __init__.py re-exports leads to the file that defines it; the names of models and modules that Django, SQLAlchemy and Celery write in strings (approximate); the roots where a module name starts; the packages of the repository; and what gives no line. The third of eight files on the Python reader. Built."
tags: [ikarita, spec, python, issue-10]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-24T07:58:24+09:00" }
---

This file is the third of eight files on the Python reader (release A).
[32a](/spec/32a-python-reader.md) gives the Apps and
[32b](/spec/32b-python-inside.md) the kept files.

# The facts

| Fact | From → to | Exact | Place |
| --- | --- | --- | --- |
| `import` (D217) | file → file, by an import that the roots resolve | **yes** | the line of the statement |
| `constant` (02b) | file → file, by a name in a string that a framework resolves, or by an import that works only from the folder of the script | **no**: dashed | the line |
| `package-dependency` (D217) | App → App, by a manifest | yes | the line of the name in the manifest |

- No new fact is needed, so the map data keeps its `format` for this
  reader (D640). The text of `constant` in 02b then also names Python strings.
- For one `from`, `to`, fact and file, the reader gives the fact with the
  lowest line. A file never relates to itself (D132). Cycles are normal.

# Why an import is exact

The reference of Python ("The import system") gives one meaning to a
dotted name: each part before the last is a package, and a package is a
folder on the search path. The import names the file, and the reader sees
the file in the tree. There is no type to guess. So the line is solid, as
in Go and JavaScript (19c), and unlike a constant of Ruby.

What stays unknown is the search path itself. A program can change
`sys.path` while it runs. The reader does not follow this; "The roots"
says where it looks.

# The imports that count

| Form | Example |
| --- | --- |
| `import`, also with `as` | `import shop.orders.models as m` |
| `from … import`, absolute | `from shop.orders.models import Order` |
| relative (the dots) | `from . import views`, `from ..core import db` |
| a star import | `from .base import *` |
| `importlib.import_module` and `__import__` with a fixed text; with a second argument that is `__name__` or `__package__` for a name with a dot | `import_module("shop.plugins.stripe")` |
| `lazy import` (Python 3.15) | `lazy from shop import reports` |

- **They count at any place in the file** (D620): in a function, in `try`,
  in both branches of an `if`. Python developers put an import in a
  function to break a cycle or to start faster. In open-webui, 400 of 2 207
  lines exist only because of such an import; in superset, 1 103 of 8 011.
- **`if TYPE_CHECKING:` counts too** (D620), as `import type` of
  JavaScript (D224). The import never runs, but a change of the class can
  make the annotation of the other file false. In langchain-core, 178 of
  762 lines and in polars 353 of 1 524 exist only there.
- `from __future__ import …` gives nothing.
- A dynamic import with another argument gives the entry `imports whose
  module is not a fixed text`, at the first such line of each file.
- `import a.b.c` also runs `a/__init__.py` and `a/b/__init__.py`. This
  gives no line: each file of a package would have one.

# The roots (D621)

A **root** is a folder where an absolute module name starts. The reader
tries the roots of the App in this order. The first that has the name wins.

1. **The folders that the manifest names:** `package-dir` and
   `packages.find.where` of setuptools; `from` in `packages` of Poetry;
   the folders above the names in `packages` and `sources` of the wheel
   target of hatch; `module-root` of `uv_build`; `python-source` of
   maturin.
2. `src/` in the App folder, when it is there and has no `__init__.py`.
3. The folder of `manage.py`: Python puts the folder of the script that
   starts first on the path.
4. The App folder.
5. A folder with no `__init__.py`, directly in the App folder, that
   directly holds the package of the name (`backend/open_webui`), when
   exactly one such folder has it. This is the case of a program that a
   Dockerfile starts from a folder below the manifest.

**With no root that has the name:**

6. **The folder of the file itself**, when the file is not in a package.
   The documentation of `sys.path` says that the first entry is the folder
   of the script. The file can also be started from another place, so this
   line is dashed (`constant`).
7. The roots of each App of the repository that the App names in its
   manifest ("The packages of the repository"), then of the one App whose
   package has this first name (`langchain_openai` and `langchain-openai`):
   the solid line goes to the file in that App (D663). Code often imports an
   optional package that its manifest does not name.
8. Else a module of Python itself (a fixed list, `sys.stdlib_module_names`
   of 3.15) or a third-party package: no relation. 32d looks at it. When
   the first part of the name **is** a folder of the App and the rest is
   not found, the entry `imports of a file that the repository does not
   hold`: mostly a file that a tool writes (`_version`, `_pb2`).

**For one name in one root:** the folder `x/` with an `__init__.py` wins
over `x.py`, and `x.py` wins over a folder with no `__init__.py`. This is
the order of the finder of Python. A relative import starts at the package
of the file and uses no root.

A left-out file that an import finds comes back (32b), or gives nothing
when it is a test or a migration.

# From a name to its file

`from shop.orders import Order` can mean three things. The reference says:
first an attribute of the module, then a submodule. The reader does the
same (D622):

1. The module of the `from` is a file `F`. When `F` **defines** the name at
   its top level (a class, a function, a value, also in `if`, `try` and
   `with`), the line goes to `F`.
2. When `F` gets the name from another import, the reader **follows** it:
   the line goes to the file that defines the name. It follows at most 8
   steps and each step once, through names with `as`, and through a star
   import whose module defines the name (`__all__` limits it when it is a
   fixed list).
3. When `F` is an `__init__.py` and the folder has a file or a folder with
   that name, the line goes there: `from . import views` → `views.py`.
4. When a third-party package defines the name, or when nothing does (a
   `__getattr__`, a compiled module), the line goes to `F`. When `F` has
   no box, it goes to the folder part.

`import a.b` with no name goes to the file of `a.b`.

**Why the reader follows a re-export.** `__init__.py` often only repeats
names. Without step 2, the map shows a wheel with one hub, and the file
that has the code shows "used by" almost nobody. This is question 4, and
the answer would be false:

| Repository | Lines to an `__init__.py`, not followed | Followed |
| --- | --- | --- |
| langchain-core | 181 of 700 | 9 of 762 |
| netbox | 959 of 3 259 | 262 of 3 538 |
| polars | 317 of 1 376 | 65 of 1 524 |
| saleor | 1 951 of 9 505 | 1 213 of 10 051 |

- The item of `found` has the line of the import and no name, as each
  `import` of JavaScript. So the person can open the line and see the short
  address.
- The JavaScript reader does not follow an `index.ts` (19c). A later
  release can give it the same rule; this spec does not change it.
- **The line is exact.** Each step is a statement of the code. When two
  star imports can give one name, the last one wins, as in Python.

# Names in strings (D623)

Django and SQLAlchemy name a model in a string to break a cycle of
imports. Without these lines, a map of a Django app misses real relations
between models: in netbox, 270 of 285 relation fields use a string.

| Form | Goes to |
| --- | --- |
| `ForeignKey("Customer")`, `OneToOneField`, `ManyToManyField` (also `to=`, `through=`), `ParentalKey` | the class in the models of the same Django app |
| `ForeignKey("customers.Customer")` | the models of the Django app with the label `customers`: the `label` of its `AppConfig`, else the last part of its name |
| `ForeignKey(settings.AUTH_USER_MODEL)`, `get_user_model()` | the model that `AUTH_USER_MODEL` of the settings names |
| `apps.get_model("customers", "Customer")`, `get_model("customers.Customer")` | the same |
| `include("shop.orders.urls")` in a `urls.py`; `ROOT_URLCONF` | the file of that module |
| a class path in a fixed list of settings: `MIDDLEWARE`, `AUTHENTICATION_BACKENDS`, and the keys `DEFAULT_…_CLASSES` of `REST_FRAMEWORK` | the file of that class |
| `import_string("shop.plugins.Stripe")` | the same |
| `relationship("Customer")`, `Mapped["Customer"]`, `Mapped[list["Customer"]]`, a field `list["Item"]` of an `SQLModel` class | the one class with this name among the `database models` of the App (32b) |
| `send_task("shop.tasks.close")` | the file of that function |

- **These lines are dashed** (`constant`): a framework resolves the string,
  and a setting can change it. The item of `found` is the call as written
  (`ForeignKey customers.Customer`), as D567 for CakePHP.
- `"self"` gives nothing. `ForeignKey("users.id")` of SQLAlchemy names a
  table, not a class: it gives nothing (D45).
- A Django app with the models in a folder: the class is found through
  `models/__init__.py` by the rule of re-exports.
- A name that no kept file has (`"auth.Group"`, `"wagtailimages.Image"`)
  gives nothing: the framework or a package has it.
- **`INSTALLED_APPS` gives no line.** It names each app of the project, so
  it would draw a line from the settings to each box. It gives the word
  `Django app` (32b).
- A signal (`@receiver(post_save, sender=Order)`) names the class by an
  import, so its line is there. The function that sends a signal and the
  function that gets it have no line between them: the general entry says
  it.

# What gives no line

- **A method call on a value** (`order.total()`): the reader knows no
  types. The import of the class gives the line.
- **A base class gets its line**, unlike D424 and D571. Python has no fixed
  name for the base class of an app, and the most used file of the
  measure is a file of types or of settings, not a base class. The folder
  map joins the lines of a folder (20a).
- **Dependency injection by type** (`Depends(get_db)` of FastAPI) needs no
  rule: the file imports the function.
- **An import by a plugin system** (`entry_points`, `pkgutil`,
  `autodiscover_tasks`): the general entry.

# The packages of the repository

A `package-dependency` from App A to App B when the dependencies of A name
the `name` of exactly one App B, after the normalization of the
specification (lowercase; each run of `-`, `_` and `.` is one `-`). This
covers a workspace of uv (`tool.uv.sources`) and `path` of Poetry. A
`requirements.txt` with `-e ./packages/money` names the App of that
folder. A development group and `optional-dependencies` do not count (D35).

An import from A to a file of B by step 7 is the exact fact `import`. When
only the App is known, the line goes to the App (19c).

# What the map did not look for

| Text | Place |
| --- | --- |
| `functions and classes that a signal, a plugin or a name in a string gives` | the repository (general) |
| `imports whose module is not a fixed text` | the first of each file |
| `imports of a file that the repository does not hold` | the first line of each name in an App |
| `Python routes, templates and commands`; `Python schedules, addresses, content folders and notebooks` | until release B; until release C |

# Related

- [Inside an App](/spec/32b-python-inside.md), [the services](/spec/32d-python-services.md)
- [The imports of JavaScript](/spec/19c-js-imports.md)
- [The content of a part](/spec/02b-part-content.md)
