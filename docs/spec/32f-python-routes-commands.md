---
type: Spec
title: "ikarita spec 32f — the Python reader, release B: routes, templates, commands and MCP tools"
description: "How release B of the Python reader reads the routes of FastAPI (decorators, APIRouter, include_router), Flask (route, blueprints, add_url_rule, MethodView), Django (urls.py with include, class-based views) and the routers of Django REST framework into REST entry points on the function that answers, lists the templates that a view renders and the pages of Streamlit, the commands (project.scripts, manage.py, Click, Typer, Flask) and the tools of an MCP server; with the forms that give nothing. The sixth of eight files on the Python reader. A draft."
tags: [ikarita, spec, python, issue-10]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-30T09:25:27+09:00" }
---

This file is the sixth of eight files on the Python reader (release B). It
needs release A (32a to 32e). It answers "what can a user, a program or a
model reach, and which code answers?".

# The rule for each route

As for Rails (D415) and PHP (D576), a route is an item of its part, not a
box (D630).

- **The item:** an entry point of the interface `rest`, label `<METHOD>
  <path>`, one item for each method. The path has one `/` before it and is
  as the framework writes it: `/items/{item_id}` (FastAPI),
  `/notes/<int:id>` (Flask), `/articles/<int:year>/` (Django).
- **The owner** is the file of the function or class that answers. The
  **place** is the line of its `def`; for a class with a method `get` or
  `post`, the line of that method.
- **The path is the whole address.** The prefixes of routers, blueprints
  and `include` come before it. A person knows `/api/v1/orders`, not
  `/orders`.
- **A prefix that is not a fixed text** (D631). The reader follows a name to
  its one fixed value, also in another file, and an attribute of an object
  of a settings class to the fixed default of its field: the FastAPI
  template writes `prefix=settings.API_V1_STR`. When the prefix stays
  unknown, the item is there with `…` in its place (`GET /…/items/{id}`),
  and the entry `routes whose path is not a fixed text`, the words of 31e
  (D650). Reason: 350 routes with an unknown start say more than no route.
- A part of the path itself that is not a fixed text is `…` too.
- A function that no kept file holds gives no item, and the entry `routes
  whose controller is not on the map` (27e).
- An `if` around routes: each branch counts.
- The limit is the `Budget` of 03c for each App.

**How complete the fixed texts are:** in open-webui, each of the 831 route
decorators has a fixed path; in microblog, 27 of 27; in healthchecks 155 of
191 paths of `urls.py`. The other 36 start with one name, `prefix`, which is
`""` and gets another value inside an `if`. The value outside each `if` is
the default, so the reader takes it, as for the engine (32d).

# FastAPI

| Form | Gives |
| --- | --- |
| `@app.get("/x")`, `post`, `put`, `patch`, `delete`, `options`, `head`, `trace`; also `path=` | one route |
| `@app.api_route("/x", methods=[…])`, `add_api_route("/x", f, methods=[…])` | one for each method |
| `@app.websocket("/ws")` | `WS /ws` |
| `APIRouter(prefix="/orders")` | a prefix of its routes |
| `app.include_router(orders.router, prefix="/api")`, also of a router in a router | a prefix before that; a router that two calls include gives its routes two times |
| `app.mount("/admin", admin_app)` with a `FastAPI` of the App | a prefix |
| `mount` with `StaticFiles` | the static folder (32b) |

- **`app` and `router` are not found by their name.** The object must come
  from a call of `FastAPI` or `APIRouter`, in the file or by an import. So
  `cache.get("/x")` is no route.
- A router that no call includes keeps its own prefix, and its routes
  start with `…`.

# Flask

| Form | Gives |
| --- | --- |
| `@app.route("/x")`, `@bp.route("/x")` | `GET`: the documentation says that a route answers only to `GET` by default |
| `methods=["GET", "POST"]` | one for each method |
| `@app.get`, `post`, `put`, `delete`, `patch` | one route |
| `add_url_rule("/x", view_func=f)`, `view_func=C.as_view("x")` | the methods of the class `C(MethodView)`; else `methods`, else `GET` |
| `register_blueprint(bp, url_prefix="/p")`; `Blueprint(…, url_prefix="/p")` | a prefix; the first wins when both are there. A blueprint in a blueprint joins the two |

`HEAD` and `OPTIONS`, which Flask adds itself, give no item. Two decorators
on one function give two items. An endpoint of a package
(`Flask-RESTful`, `Flask-AppBuilder` with `@expose`) gives the entry `routes
that a package adds` one time for each file, the words of 31e: superset has
387 such routes, so this is the first form to add when a person asks (32h,
"Out of scope").

# Django

The reader starts at `ROOT_URLCONF` of the settings, else at the `urls.py`
beside the settings, and walks `urlpatterns`.

| Form | Gives |
| --- | --- |
| `path("orders/<int:id>/", views.show)` | `ANY /orders/<int:id>/` |
| `re_path(r"^orders/(?P<id>[0-9]+)/$", …)`, `url(…)` | `ANY /orders/<id>/`: `^` and `$` go, and a named group is `<name>`; `…` for each other open part ([33m](/spec/33m-request-map-python-django.md), D1165) |
| `OrderList.as_view()` | the class; when it declares `get`, `post`, … itself, one item for each; else `ANY` |
| `include("orders.urls")`, `include(orders_urls)`, `include([ … ])`, `include((patterns, "app"))` | a prefix, and the walk goes there |
| `urlpatterns += [ … ]`, `[ … ] + other`, `i18n_patterns(…)` | as Django; `i18n_patterns` puts `/<language>` before the path |
| a view inside a call: `csrf_exempt(view)`, `login_required(view)`, `cache_page(60)(view)`, `partial(view, …)` | the view |
| `TemplateView.as_view(template_name="about.html")`, `RedirectView` | the file of the `urls.py` owns it, and the template is its page; a redirect gives nothing |
| `admin.site.urls`, `include("allauth.urls")` of a package | one item `ANY /admin/*` on the file of the `urls.py`: the person sees that this address exists |

**The methods.** Django does not write the method in `urls.py`, so the
label has `ANY`, unless the view says it: `@require_POST`, `@require_GET`,
`@require_http_methods([…])`, `@api_view([…])` of the API framework, or the
methods of its own class and of its base classes, also those of the generic
views of Django and of the API framework (D669).

**The routers of Django REST framework.** `router.register(r"orders",
OrderViewSet)`, and `include(router.urls)` for the prefix:

| The class has | Gives |
| --- | --- |
| `ModelViewSet` | `GET` and `POST /orders/`; `GET`, `PUT`, `PATCH`, `DELETE /orders/{pk}/` |
| `ReadOnlyModelViewSet` | the two `GET` |
| `GenericViewSet` or `ViewSet` | the actions that it declares (`list`, `create`, `retrieve`, `update`, `partial_update`, `destroy`) or takes from a mixin of the framework |
| `@action(detail=True, methods=["post"])` on `close` | `POST /orders/{pk}/close/`; `url_path` wins |

- The lookup is `lookup_url_kwarg`, else `lookup_field`, else `pk`.
  `trailing_slash=False` removes the last `/`. The API root of
  `DefaultRouter` is a route of the framework: no item.
- A class whose bases are in another kept file is followed (32c). With an
  unknown base, only the declared actions count.
- A router class of the app itself with the base `DefaultRouter` or
  `SimpleRouter` counts as that router; with methods of its own, the entry
  `routes that a package adds` names it (D672).
- **The value of `urlpatterns`** (D1158) is the one that Django gets at the end of the file: the last value, and what the code adds after it. The
  name inside its own new list (`urlpatterns = [path("", include((urlpatterns, "shop")))]`) means the list before this line. A list
  in an `if` that only puts the same routes below another start adds no address; the entry `routes whose path is not a fixed text` has
  its place. The list of an import with the same name counts when the file only adds to it. Two lists that include each other stop at
  the second visit. A list deeper than the limit gives `entries of django-route over the limit of the map`.

# Templates (D632)

A template is an item of the interface `page` on the file that renders it,
as the views of Rails and PHP (D416, D578): no box and no line.

| Framework | The code | The file | Label |
| --- | --- | --- | --- |
| Django | `render(request, "orders/list.html")`, `render_to_string`, `get_template`, `TemplateResponse`, `template_name = "…"` in a class | `templates/` of a Django app, or a folder of `DIRS` of `TEMPLATES` | `orders/list.html` |
| Django, a generic view with no `template_name` | `ListView`, `DetailView`, `CreateView`, `UpdateView`, `DeleteView` with `model = Order` | `<app>/order_list.html`, `_detail`, `_form`, `_confirm_delete` | the same |
| Flask | `render_template("notes/show.html")` | `templates/` beside the Flask file, or `template_folder` | `notes/show.html` |
| FastAPI | `templates.TemplateResponse(request, "item.html")`, or `name=` | the folder of `Jinja2Templates(directory=…)` | `item.html` |

- The item needs its file in the tree, so it is exact. A template of a
  package gives nothing. When two folders hold the name, the first folder
  in the order of Django wins.
- A name that is not a fixed text gives the entry `views with a name that
  is not a fixed text`. A template that no code names is no item. The
  content of a template is not read.
- **Streamlit:** each file directly in `pages/` beside a file that imports
  `streamlit` is a page, with the label of its address (`1_Sales.py` →
  `/Sales`), and so is the file of each `st.Page("reports.py")`.
- An `HTMLResponse` with text in the code is no template.

# Commands (D633)

A command is an entry point of the interface `cli` on its file.

| Form | Label |
| --- | --- |
| `[project.scripts]`, `gui-scripts`, `console_scripts`: `parcel = "parcel.cli:main"` | `parcel`, on the file of the function; the place is its `def` |
| `management/commands/close_orders.py` with a class `Command`; a name with `_` first does not count | `manage.py close_orders` |
| Click: `@click.command("say")`, `@cli.command()`, a `@click.group()`, `add_command` | the program and the path of groups: `parcel send`. With no name: the name of the function with `-` for `_` |
| Typer: `@app.command()`, `app.add_typer(users, name="users")` | the same |
| Flask: `@app.cli.command("seed")`, `@bp.cli.command`, an `AppGroup` | `flask seed`; the commands of a blueprint have its name before them |
| `__main__.py` of a package, when no script starts the same function | `python -m parcel` |

- **The program** is the script of the manifest that starts the group; with
  none, `python -m <package>` or `python <file>`; with none of them, the
  label starts with `…` (D675).
- `argparse` with sub-commands gives only the program. The entry `commands
  of argparse` says it.
- A description of a command (`help=`, the docstring of the function) is a
  text for the terminal, not the description of the part (as D579).

# The tools of an MCP server (D634)

The brief names MCP as one of the ways into an app, and many MCP servers
are in Python.

| Form | Gives |
| --- | --- |
| `@mcp.tool()`, `@mcp.tool("name")`, `name=`, `mcp.add_tool(f)` on an object that `MCPServer` (`mcp`, version 2) or `FastMCP` (`mcp` before version 2, and `fastmcp`) made | an entry point of the interface `mcp`, label `tool <name>`; with no name, the name of the function |

- `main.mount(jira, namespace="jira")` puts `jira_` before the names (D676).
- Its owner is the file of the function. A resource and a prompt give
  nothing in this release: the list of 02b has only `tool`. The entry
  `resources and prompts of an MCP server` says it.
- A tool of an agent library (`@tool` of LangChain or smolagents) is no
  entry point: only the program itself calls it. The file and its import
  are on the map.

# The order of work

Each slice ends with its own commit and with passing tests. The tests of a
slice are in the same commit.

| # | Slice | Its proof |
| --- | --- | --- |
| 1 | **The parse.** The calls, the decorators, the lists of `path(…)` and the fixed texts of a file as small expressions; the methods of a class; the search gives the file and the name of an item | The unit tests of each form |
| 2 | **The routes of FastAPI and Flask,** with the prefixes of routers and blueprints | `python-fastapi-routes`, `python-flask-routes` |
| 3 | **The routes of Django** and of Django REST framework | `python-django-routes` |
| 4 | **The templates** and the pages of Streamlit | the same three examples |
| 5 | **The commands** | `python-commands` |
| 6 | **The tools of an MCP server** | `python-mcp-server` |
| 7 | **The badge** of an output that does not fit in its box (12g) | A browser test in three engines |
| 8 | **The end.** The speed test, the real apps with a count of found, missing and wrong routes, the pictures, the README, the guide, `llms.txt`, 32h and the rows of the other specs | All tests, also the browser suite in three engines |

# What the build found

The build added D668 to D678. The proof on public apps, read only as text:

| App | The list to compare | Found | Missing | Wrong |
| --- | --- | --- | --- | --- |
| the FastAPI template (`full-stack-fastapi-template`) | the generated client of its website | 23 of 23 | 0 | 0 |
| open-webui | its 827 route decorators with the prefixes of the routers, by a separate script | all, 855 routes | 0 | 0 |
| microblog | its 27 route decorators | all, 35 routes | 0 | 0 |
| healthchecks | the paths of its `urls.py`, by a separate script | 179 of 179 | 0 | 0 |
| NetBox, the API | its `contrib/openapi.json` | 858 of 1 256 | 398 | 0 |
| mcp-atlassian | its 98 tool decorators | 98 of 98 | 0 | 0 |
| llm | its 47 command decorators | 47 of 47 | 0 | 0 |

- Of the 398 of NetBox, 396 are the methods for many items at once that its
  own router adds (D672), and two come from a package and from a method of
  a view set. The map names the router.
- Three routes of the NetBox map are not in its file, but its code has
  them: the file leaves out two pages of plugins and the first page.
- Many views of NetBox come from its function `get_model_urls`: the map
  shows their addresses with `*` (D671).

# What release B adds to the lists

- **Patterns** (03c): `fastapi-route`, `flask-route`, `django-route`,
  `drf-route` (`rest`); `django-template`, `flask-template`,
  `fastapi-template`, `streamlit-page` (`page`); `python-script`,
  `django-command`, `click-command`, `typer-command`, `flask-command`
  (`cli`); `python-mcp-tool` (`mcp`).
- **Entries:** those of 31e: `routes whose path is not a fixed text`,
  `routes whose controller is not on the map`, `routes that a package
  adds`, `views with a name that is not a fixed text` and `commands with a
  name that is not a fixed text`; and `commands of argparse`, `tools with a
  name that is not a fixed text` and `resources and prompts of an MCP
  server`.
- **Examples:** `python-fastapi-routes`, `python-flask-routes`,
  `python-django-routes`, `python-commands`, `python-mcp-server` show each
  form of the tables.
- **Tests:** each row; a prefix in a prefix; a router that two calls
  include; a loop of `include`; a view behind three decorators; a file of
  routes with an error. The worker compares the routes of one public app of
  each framework with the list that the framework prints (`flask routes`,
  `app.routes`, the resolver of Django), in a folder outside the
  repository. The reader never runs the framework.
- **The speed:** the test of 32e also gets 1 000 routes, 300 `include` and
  1 000 templates.

# Related

- [The relations](/spec/32c-python-relations.md), [release C](/spec/32g-python-jobs-addresses.md)
- [The routes of Rails](/spec/27e-ruby-rails-later.md)
- [Pages and routes of frameworks](/spec/22c-website-api-pages.md)
