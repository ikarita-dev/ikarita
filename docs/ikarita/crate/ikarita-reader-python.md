---
type: Part
title: "crate ikarita-reader-python"
description: "Reads the Python code of a repository: the Django, FastAPI and Flask apps, the packages and the scripts, their folders and files, the imports between them, and the services and databases that they use."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `ikarita-reader-python`

# crate `ikarita-reader-python`

- Kind: crate
- Output: library
- Code: [`crates/reader-python/src/lib.rs`](../../../crates/reader-python/src/lib.rs)

## What it does

The description file:

> Reads the Python code of a repository: the Django, FastAPI and Flask apps, the packages and the scripts, their folders and files, the imports between them, and the services and databases that they use.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 4d469bb. The code changed after this text.

The `description` in `Cargo.toml`: The Python reader: the Django, FastAPI and Flask apps, the packages and the scripts of a repository, their folders and files, and the imports between them.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](ikarita-model.md) · exact · Cargo dependency, `use` line, path in the code, and 69 relations of parts inside · [`crates/reader-python/Cargo.toml:11`](../../../crates/reader-python/Cargo.toml#L11)

Indirect: 1 more part, through the parts above.

## Used by

- [crate `ikarita`](ikarita.md) · exact · Cargo dependency · [`Cargo.toml:86`](../../../Cargo.toml#L86)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita("crate ikarita · library, binary")
  crate__ikarita_model("crate ikarita-model · library")
  crate__ikarita_reader_python("crate ikarita-reader-python · library"):::this
  crate__ikarita --> crate__ikarita_reader_python
  crate__ikarita_reader_python --> crate__ikarita_model
  classDef this stroke-width:3px
```

## Inside

This part has 29 parts inside, 1 related part outside and 164 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-python::comments`](ikarita-reader-python/comments.md) · Finds the comments and the docstrings of a Python file, so that a new text is no change of the code. · uses 2, used by 0
- [module `ikarita-reader-python::facts`](ikarita-reader-python/facts.md) · Joins the parts, the lines and the services of a run into the facts for the core. · uses 16, used by 0

### Row 2

- [module `ikarita-reader-python::entry_points`](ikarita-reader-python/entry_points.md) · Adds the routes, the pages, the commands and the tools of Python to the parts that answer them. · uses 8, used by 1

### Row 3

- [module `ikarita-reader-python::jobs`](ikarita-reader-python/jobs.md) · Makes one job for each schedule that Celery, APScheduler or Airflow declares, with the line to its code. · uses 7, used by 1
- [module `ikarita-reader-python::lines`](ikarita-reader-python/lines.md) · Draws the lines between Python files: the exact ones from imports, the dashed ones from names in strings, and the ones between Apps from the manifests. · uses 9, used by 1
- [module `ikarita-reader-python::pages`](ikarita-reader-python/pages.md) · Finds the templates that the code of Django, Flask and FastAPI shows. · uses 7, used by 1
- [module `ikarita-reader-python::services`](ikarita-reader-python/services.md) · Finds the outside services and the databases that Python code declares and uses, and the variables that it reads. · uses 10, used by 1
- [module `ikarita-reader-python::statics`](ikarita-reader-python/statics.md) · Finds the static folders of Django, Flask and FastAPI. · uses 7, used by 2
- [module `ikarita-reader-python::strings`](ikarita-reader-python/strings.md) · Finds the files of the models, modules and classes that a framework takes as a name in a string. · uses 6, used by 1

### Row 4

- [module `ikarita-reader-python::databases`](ikarita-reader-python/databases.md) · Finds the one database engine of a Python App: from the settings of Django, a fixed address, a driver, .env.example or a default. · uses 6, used by 1
- [module `ikarita-reader-python::parts`](ikarita-reader-python/parts.md) · Makes the parts of a Python App: its box, its folders and its files, with their words, labels and descriptions. · uses 9, used by 7
- [module `ikarita-reader-python::words`](ikarita-reader-python/words.md) · Gives each App and part its word, for example FastAPI app, Django models or Flask blueprint, and the App its tags. · uses 6, used by 3

### Row 5

- [module `ikarita-reader-python::apps`](ikarita-reader-python/apps.md) · Finds the Python Apps of a repository from their manifests, manage.py and code with no manifest, and says which App owns a file. · uses 5, used by 10
- [module `ikarita-reader-python::commands`](ikarita-reader-python/commands.md) · Finds the commands that a person can type: the scripts of the manifest, the commands of Django and the groups of a library. · uses 7, used by 1
- [module `ikarita-reader-python::manifest`](ikarita-reader-python/manifest.md) · Holds the facts of the manifest of a Python App: its name, its description, its packages and the folders where a module name starts. · uses 2, used by 7
- [module `ikarita-reader-python::reads`](ikarita-reader-python/reads.md) · Turns the paths that the code reads into paths of the repository, for the content folders. · uses 6, used by 1
- [module `ikarita-reader-python::tools`](ikarita-reader-python/tools.md) · Finds the tools that an MCP server gives to an assistant. · uses 4, used by 1

### Row 6

- [module `ikarita-reader-python::parse`](ikarita-reader-python/parse.md) · Holds what the reader takes from one Python file, and starts the parse with tree-sitter. · uses 4, used by 20
- [module `ikarita-reader-python::request`](ikarita-reader-python/request.md) · The path of a request in a FastAPI app (33k): the steps from each route to the functions and the tables that it can reach. · uses 8, used by 3

### Row 7

- [module `ikarita-reader-python::look`](ikarita-reader-python/look.md) · Follows a name of the code to its value, its object, its function or its class, also in another file. · uses 5, used by 10
- [module `ikarita-reader-python::routes`](ikarita-reader-python/routes.md) · Collects the routes of the Python frameworks and the entries of what the code does not say. · uses 6, used by 4

### Row 8

- [module `ikarita-reader-python::describe`](ikarita-reader-python/describe.md) · Takes the description of a Python part from its docstring or its manifest, and drops a text that only repeats a name. · uses 4, used by 2
- [module `ikarita-reader-python::keep`](ikarita-reader-python/keep.md) · Decides which Python files are on the map, and why each other one is left out: tests, migrations, virtual environments, scripts, generated code. · uses 3, used by 5
- [module `ikarita-reader-python::resolve`](ikarita-reader-python/resolve.md) · Finds the files that an import reaches, and follows a name through the __init__.py files to the file that defines it. · uses 4, used by 11
- [module `ikarita-reader-python::run`](ikarita-reader-python/run.md) · Runs the reader: it finds the Apps, parses the kept files, and brings back a left-out file that kept code imports. · uses 6, used by 8

### Row 9

- [module `ikarita-reader-python::entries`](ikarita-reader-python/entries.md) · Holds the texts that say what the map did not look for in Python code. · uses 3, used by 9
- [module `ikarita-reader-python::kinds`](ikarita-reader-python/kinds.md) · Declares the kinds of the Python parts: the App, the folder and the file. · uses 1, used by 5
- [module `ikarita-reader-python::notebook`](ikarita-reader-python/notebook.md) · Reads a notebook: its title and the code of its cells, never an output. · uses 2, used by 1
- [module `ikarita-reader-python::paths`](ikarita-reader-python/paths.md) · Knows the files and folders of the repository, and which file is Python code. · uses 1, used by 21
