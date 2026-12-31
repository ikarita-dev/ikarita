---
type: Spec
title: "ikarita spec 33m — the path of a request in Django"
description: "The third step for Python: the path of a request in a Django app and in its REST framework, the tables of Django models, what counts as a read and as a write, each with a line of a public app; what stays a gap and its words; and the plan judged on six public apps and on the statements that Django sent in the tests of three of them."
tags: [ikarita, spec, reader, python, page]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-31T23:00:22+09:00" }
---

This file is the plan of step 3, and what the program does now. The lead accepted the plan on 2026-12-30, with D1154 to D1157. What the build changed is in "What the program does". The picture, the card and the checks
are the ones of [33k](/spec/33k-request-map-python.md) and [33l](/spec/33l-request-map-python-orm.md). The map has the routes of
Django and of its REST framework since [32f](/spec/32f-python-routes-commands.md), with the line of the code that answers. The path starts there.
It is for Django, for Django REST framework, and for a FastAPI app with Django models (khoj).

# Which class is a table (D1154)

| Form | A real line | The table |
| --- | --- | --- |
| a model | healthchecks, `hc/api/models.py:192`, `class Check(models.Model)` | the name of the app, then the class: `api_check` |
| a base with `abstract = True` | paperless-ngx, `documents/models.py:37`, `class ModelWithOwner(models.Model)` | none; its fields go to each model below it |
| `db_table` in `Meta` | the form of Django | its text |
| `proxy = True` | netbox, `account/models.py:13` | the table of its base |
| a model below another model | the form of Django | its own table, and the one of the base |
| `ManyToManyField` with no `through` | healthchecks, `channel.checks` | one more table, `api_channel_checks` |
| the user of Django | `User`, `get_user_model()`, `settings.AUTH_USER_MODEL` | `auth_user`, or the model that the settings name |

- **The name of the app** is `label` or the last part of `name` of its `AppConfig`; without one, the folder of `models`.
- **`abstract` does not go down to the next class.** A first version of the study did this wrong: 26 of the 147 tables of netbox were missing.
- **A migration is no source.** It gives no table and no box. The classes have the names of today.
- The card of a table has the first sentence of the docstring of its class (D1152).

# How a request goes on from its view (D1155)

| Form | A real line | What the reader does |
| --- | --- | --- |
| a function | healthchecks, `accounts/urls.py:8`, `views.add_project` | its body, and the decorators of the repository on it |
| a class of Django | babybuddy, `core/views.py:113`, `class BMIAdd(CoreAddView)` | the methods that Django calls, in the class and in its bases: `get_queryset`, `get_context_data`; `form_valid` only for a `POST` |
| what the base does itself | the same class, with `model = models.BMI` | `CreateView` writes the table, `ListView` and `DetailView` read it, `UpdateView` and `DeleteView` do both |
| a `ViewSet` | babybuddy, `api/views.py:79`, `BMIViewSet` | each URL has its action: `list` and `retrieve` read, `create` writes, `destroy` reads and writes |
| an action of its own | linkding, `api/routes.py:92`, `@action(methods=["post"], detail=True)` | its function only |
| a form, a serializer | babybuddy, `core/forms.py:280`, `BMIForm` | the model of its `Meta`, its checks, its `save`, and the serializers inside it |

**A method of a base has the class of the view,** as D1150: in netbox, `NetBoxModelViewSet.perform_destroy` deletes from the table of the view
that the URL names, not from all.

# What is a read, and what is a write (D1156)

| The code | A real line | It is |
| --- | --- | --- |
| a query from `objects`, or from a manager of the app | paperless-ngx, `documents/bulk_edit.py:710`, `Document.global_objects.filter(…)` | a read; the method of an own manager is a step |
| `get_object_or_404(Project, …)` | healthchecks, `accounts/views.py:711` | a read |
| `create`, `bulk_create`, `update`, `delete`, `save`, also `acreate`, `asave` | khoj, `database/adapters/__init__.py:147`, `NotionConfig.objects.acreate(…)` | a write |
| `get_or_create`, `update_or_create` | healthchecks, `api/models.py:1477` | a read and a write |
| `select_related`, `prefetch_related`, and `a__b` in a query | healthchecks, `accounts/models.py:245`, `order_by("project__name", …)` | a read of each table on the way |
| a relation of a row | healthchecks, `accounts/models.py:490`, `self.owner` | a read; not for `owner_id` |
| the other side of a relation | healthchecks, `accounts/models.py:537`, `self.channel_set` | a read, also with `related_name` |
| `add`, `set`, `remove`, `clear` of a relation | healthchecks, `accounts/views.py:99`, `channel.checks.add(check)` | a write of the table between the two |
| `delete`, with `on_delete` | healthchecks, `accounts/models.py:473`, `ForeignKey(User, models.CASCADE)` | a write of each table that goes too; `SET_NULL` is a write, `PROTECT` a read |
| a new value for a field of a row | `profile.sort = …` | **nothing.** Django writes only at `save()`. This is not as in SQLAlchemy |
| `save(…)` of the model itself | linkding, `bookmarks/models.py`, `GlobalSettings.save` | a step, and the write |

- **Signals are a step:** `@receiver(post_save, sender=…)` and `post_save.connect(…)`. babybuddy, `webhooks/signals.py:73`, has no `sender`, so it runs for
  each model. A signal of the app itself (`document_consumption_finished.connect(add_inbox_tags)`, paperless-ngx) is a gap: it says `events and jobs`.
- **The type of a value** comes from the code, as before. A parameter with no type takes the one of its calls only when all calls agree. Else there
  is no line.
- `.add()` on a set of Python is no table: healthchecks, `api/views.py:359`. It was a false table in the first version of the study.

# What stays a gap, and the words

| The gap | How often the statements showed it | The words |
| --- | --- | --- |
| **the middleware and the login**, which run before each URL | 620 uses, but few tables: `babybuddy_settings`, `accounts_profile`, `bookmarks_globalsettings` | the list of the card has it: `the code before each address: sign-in, permissions, middleware` |
| **the tables of a package**: sessions, permissions, `taggit`, `axes` | 1,112 uses | new, in the list of the card: `tables that a package uses by itself, for example the sessions of Django` |
| **queries of a template**: `{% if project.have_channel_issues %}`, a tag of the app, a context processor | 192 uses | the list has it: `queries that the page itself starts` |
| **the page of a view**: the view renders a template, and the map does not name it | seen in babybuddy and linkding, not counted | wrong today: the card of the address says `The map finds no page. It can answer with data, or go to another address.` |
| the admin of Django, `path("admin/", …)` | not asked | the route `ANY /admin/*`, as today |
| GraphQL: saleor has 8 URLs and 94 tables, and 6 of them are on a path | not asked | `6 of 94 tables` on the box of the database. In an open folder below `graphql/`, only which files use which ([33i](/spec/33i-inside-a-folder.md)) |
| the pages of Wagtail: bakerydemo has 25 tables, and one URL of its own | not asked | the entry for the routes of a package, as today |
| a model that the code chooses when it runs: `model_class()`, netbox | not counted | `The map cannot name the table of 1 query.`, when a `save` or a `delete` has no known row |

**The tables of the middleware need more than a sentence.** Each URL of babybuddy reads `babybuddy_settings` there. When the map adds it to each URL, then
"Addresses to check" has all 268. When the map says nothing, a person can think that nobody uses the table. The plan: not on the addresses, but on the
card of the table, `Each request reads it, in babybuddy/middleware.py`. It comes only for the middleware of the repository that `MIDDLEWARE` names. This is step 3b.

# The plan on six public apps

A study program has the rules above. It takes the routes of the map of today, reads the text only, and is no part of the product.

| App | URLs on the map | With code of the app | They reach a table | Tables of the app | Reached |
| --- | --- | --- | --- | --- | --- |
| healthchecks | 179 | 178 | 155 | 12 | 11 |
| babybuddy | 268 | 264 | 257 | 20 | 20 |
| linkding | 568, now 71 (see below) | 552 | 496 | 9 | 9 |
| paperless-ngx | 182 | 180 | 172 | 23 | 23 |
| netbox | 1,221 | 946 | 926 | 147 | 145 |
| khoj (FastAPI) | 106 | 106 | 79 | 32 | 31 |

The table between two models of a `ManyToManyField` is not in the last two columns.

**khoj had 88 in the first version of this table. 79 is right.** The study took `request.user` for the user of Django. In khoj it is an object of Starlette, the library
below FastAPI, and it reads no table. So 9 addresses had a false table. The program takes `request.user` for the user of Django only in a view of Django.

- **By hand:** two groups of 28 facts, chosen by chance, were compared with the code at their place. Each group had one that is false. The first one led to the
  rule for `abstract`. The second one is a serializer that only shows rows, and it had the reads of the check of new data; the rule is now that these reads count only with
  `data=`. The facts of a cascade or of a nested serializer were not followed through all their files. This check comes again with the program, for a new group.
- **A row with no known model:** a `save` or a `delete` has no table in 2 places of healthchecks, 2 of linkding, 4 of khoj, 8 of babybuddy, 20 of
  paperless-ngx and 27 of netbox. Some of them are pictures and files, not rows.
- **netbox** has 275 URLs whose views a decorator of the app registers (`@register_model_view`, `account/views.py:388`). The map of today does not find them, and this
  stays.

# What the program does

The plan above changed at these places. Each one comes from a false table or a missing one in a public app.

| Rule | A real line | Decision |
| --- | --- | --- |
| **Lines that run only for some requests** count only for these: `if self.action == "list"`, `if request.method == "POST"`, `if created` in a function that hears a signal | linkding, `api/routes.py`, `get_queryset` | D1159 |
| **A value that only one call gives** belongs to this call: `delete(update_db=True)`, `if shop is not None`. When only some callers give it and the map does not know which, the lines are of no address, and the card says so | healthchecks, 4 false tables on the page of a check | D1160 |
| **A form knows if the table has its row:** `if self.instance.pk`. `Form(request.POST)` is for a new row, `Form(request.POST, instance=bookmark)` for the row that the view asked. When the code does not say it, both parts count | linkding, `BookmarkForm.save` | D1161 |
| **A view that chooses its serializer:** the action chooses one of them; a value of the request can choose each of them, so all count | paperless-ngx, 27 more uses | D1162 |
| **The rows that a request joins:** a form or a serializer with a field of a `ManyToManyField` in `Meta.fields` writes the table between the two. Not for `read_only`, and not for a serializer inside another one | netbox, `users/api/serializers_/users.py`, `source='object_permissions'` | D1156 |
| **Tags** of the package `taggit`. `save_m2m()` after `save(commit=False)` writes the table between, as `save()` does. The table of the tags gets a write only when the person writes words: a new word makes a tag, a choice of tags makes none | babybuddy, `core/forms.py:216`, `TaggableManager(through=Tagged)` | D1167 |
| **A form shows the others of its row,** for example its tags, when the table surely has the row. An address for a new row and for an old one gets no such line | babybuddy, `FeedingUpdate`; netbox, `ObjectEditView` | D1167 |
| **A value that a view gives to its form.** `get_form_kwargs` of the view names it, `kwargs["timer"] = …`, and the form asks `kwargs.get("timer")`. The lines that wait for it are of the addresses of this view, and of no other | babybuddy, `core/views.py:81`: `POST /sleep/add/` can remove the timer, `POST /sleep/<int:pk>/` can not | D1168 |
| **A condition and a table between two others with a local name:** `where = Q(owner__profile__open=True)`, `Link = Item.tags.through` | linkding, `bookmarks/queries.py:53` and `services/importer.py:226` | D1168 |

**The first picture.** The file of `ROOT_URLCONF` is the way in, so its folder is open. The name of a frame is true for all its files: `Django views` when each one is a view, else
`Python files` (D1163).

**The address.** A person sees no sign of a regular expression (D1165):

| The code | The map |
| --- | --- |
| `re_path(r"^logo(?:/(?P<filename>.+))?/?$")` | `/logo…` |
| `^share/(?P<slug>\w+)/?$` | `/share/<slug>` |
| `.*` at the end, after a `/` | `/*` |
| `a|b`, `[…]`, `\d+` with no name | `…` |
| `path(f"{BASE_PATH}dcim/", include(…))` | `/…/dcim/`: the start of a list of addresses ends with a `/`, as for FastAPI and Flask |

**The card.** More than 6 tables stand in a list by the folder that makes them, not by the folder that reads them (D1164). The name of a table of Django starts with the name of this folder, so
`accounts/: api_check` was easy to read in a wrong way. A table that no folder of the repository makes is below `other tables`.

**The tables between two models count** (D1166). A `ManyToManyField` makes a table, and a request can write it. paperless-ngx has 68 tables on the paths:

| | Tables |
| --- | --- |
| Models: 23 in `documents/`, and 4 in two other folders | 27 |
| Tables between two models, one for each `ManyToManyField` | 30 |
| Of Django and its packages, for example `auth_user` | 7 |
| Of SQL text, the store of the search (`paperless_ai/tables.py`) | 4 |

The card of such a table says `It joins documents_document and documents_tag`, and has no line about a comment: no person can write one there.

| App | URLs | With code of the app | They reach a table | Tables on the paths | Time of `map` |
| --- | --- | --- | --- | --- | --- |
| healthchecks | 179 | 178 | 156 | 14 | 0.27 to 0.37 s |
| babybuddy | 268 | 264 | 263 | 26 | 0.25 to 0.33 s |
| linkding | 71 | 69 | 62 | 11 | 0.23 to 0.29 s |
| paperless-ngx | 182 | 180 | 173 | 68 | 0.40 to 0.52 s |
| netbox | 1,221 | 946 | 944 | 193 | 0.75 to 0.95 s, 1.01 s at the first run |
| khoj (FastAPI) | 107 | 106 | 79 | 34 | 0.28 to 0.36 s |

**The proof by hand.** Groups of 40 uses, chosen by chance, each one followed to its end through all files. A false one gave a rule, and then a new round of 120 came. The
round before the last one had 1 false use: linkding, D1161. **The last round, on khoj, linkding and netbox, has 120 of 120.** In netbox some of them need a filter in the
URL, for example `?rack_id=`: `can read` is true, but most requests do not read this table. The rules of D1167 and D1168 came after this round. They took no use away. D1167 added 86 writes and 24 reads, all in babybuddy. Each write is of a form
or a serializer that has `tags` in its fields, and the statements show each of the 24 reads. D1168 added 54 uses in four apps, and each one was followed by hand.

**Still a gap:** a serializer inside another one that chooses its fields, a package that keeps deleted rows, a value that only some callers give (when no view of the form names it), a type
that is lost in a dictionary, `api_route` of FastAPI with more than one method, and an address that a router of the app itself makes (babybuddy, `api/urls.py:68`,
`router.add_detail_path("profile", …)`). Tags with no `through` are in a table of the package. The delete of a row has no line about its tags: the statements show a
read of the table between, and no write.

# The proof with the statements

Django gives each statement to `connection.execute_wrapper`. The tests of three apps ran in a copy, and a script joined each statement to the view of
its request. **These are the numbers of the real program,** not of the study that came before it.

| | healthchecks | babybuddy | linkding | Together |
| --- | --- | --- | --- | --- |
| Views asked, each method for itself | 229 | 263 | 78 | 570 |
| Uses in the statements | 1,043 | 2,358 | 540 | 3,941 |
| Found | 868 | 1,084 | 323 | **2,275** |
| Missing: before the view, middleware and login | 121 | 260 | 175 | 556 |
| Missing: tables of a package | 3 | 855 | 6 | 864 |
| Missing: in a template | 48 | 133 | 28 | 209 |
| **Missing: in the code of the view** | 3 | 26 | 8 | **37** |

The first three kinds are the gaps of D1157, and each card names them. The map has 2,275 of the 2,312 other uses: 98 of 100. The 37 in the code of the views:

| | The cause | A real line |
| --- | --- | --- |
| 12 | The type is lost in a loop over a dictionary | babybuddy, `babybuddy/views.py:87`, `{o.child for o in context["object_list"]}` |
| 10 | A name that the package of the tags makes, on one page | babybuddy, `core/views.py:463`, `Count("feeding")` |
| 8 | The sign-in and the new password, which a class of Django writes, and the function that hears it | linkding, `bookmarks/views/auth.py:7`, `LinkdingLoginView(auth_views.LoginView)` |
| 2 | A line of the log that goes into a table | healthchecks, `hc/logs/__init__.py:21`, `Handler.emit` |
| 2 | A class that comes as a value, `get_details_context(request, ActiveBookmarkDetailsContext)` | linkding, `bookmarks/views/contexts.py:600`, `bookmark.bookmarkasset_set.all()` |
| 1 | An object whose type the code does not say | healthchecks, `hc/integrations/sms/transport.py:55`, `profile.authorize_sms()` |
| 1 | A filter of a package that checks a value of the address, `?child=` | babybuddy, `api/views.py:35`, `filterset_class = filters.AppDataFilter` |
| 1 | A form that asks for its own class | babybuddy, `core/forms.py:60`, `if form_type == FeedingForm` |

**The program against the study.** The study found 1,940 of the same uses. In the code of the views, it had 13 uses that the program did not find at first: 11 in babybuddy and 2 in
linkding. Three rules came from them (D1168). Two of the 13 stay, the last two of the table: the study had them because it took each line, also the ones that the address does not run.

The program has 3,241 uses for these views, and the statements showed 2,275 of them. The most frequent others need a row or a branch that no test has, for example the signals of
babybuddy with an endpoint, and the delete of old pings in healthchecks. The other 966 uses are not proven by a statement: neither true nor false.

# A fault that the study found

linkding has 71 URLs, and the map said 568. Its file has `urlpatterns = [path("", include((urlpatterns, "linkding")))]`: the list goes into a new list with
the same name. The reader follows the new list again, up to its limit, and makes `/…`, `/……`, `/………`. The rule: a list with its own name inside means the list **before** this line. This
is repaired in `0.1.0-alpha.60` (D1158).

# The time

The study is not the product, so its time says little. One thing is important: on linkding it needs 43 s, and on netbox 3 s. It does not remember a value whose type it
did not find, and asks again. The program must remember "not known" too. The time of `map` is measured against `0.1.0-alpha.59` before the release, and the search for a cheap gain, also
for FastAPI, is part of this step.

# The order of work

1. The repair of `urlpatterns`: done, in `0.1.0-alpha.60`.
2. The models: names, fields, relations, tables between two, managers. The same schema as in 33l.
3. The queries and the rows, then functions as views. healthchecks and khoj are the check.
4. The classes of Django, the forms and the REST framework. babybuddy, linkding and paperless-ngx are the check.
5. `on_delete`, signals, `save` and `delete` of the model.
6. The words of the gaps, the Docs and the table of the frameworks.
7. An example `python-request-django` with the answers written by hand before the program runs. The traps: an `abstract` base, a `proxy`, two apps with one class name, `owner_id`, a
   new value with no `save`, `.add()` on a set, a signal with no `sender`, a serializer that only shows rows, and the `urlpatterns` above.
8. The six apps with the program, against the study and the statements; the times; the ten apps of 33k, whose maps must not change.
9. **Step 3b,** a release of its own: the middleware on the card of its table, and the templates (tags, context processors, methods of a row).

# The decisions

The lead accepted them on 2026-12-30.

| Decision | What it says |
| --- | --- |
| D1154 | Which class is a table, and its name; migrations are no source |
| D1155 | What Django calls by itself in a view, by the method of the request |
| D1156 | What is a read and a write; a new value with no `save` is no write; `on_delete` and signals count |
| D1157 | Middleware, templates and tables of packages stay a gap in step 3, with their words; the first two are step 3b |
| D1159 to D1161 | Which lines run for this address: the action, the method, a value of the call, the row of a form |
| D1162 | A view that chooses its serializer |
| D1167 | Tags: who writes them, who makes a new one, and which form shows them |
| D1168 | A value that a view gives to its form, and two local names |
| D1163 to D1166 | The first picture, the card, the address of a regular expression, and the tables between two models |
