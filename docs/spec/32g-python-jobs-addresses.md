---
type: Spec
title: "ikarita spec 32g — the Python reader, release C: jobs, addresses, content folders, notebooks and the calls of the JavaScript"
description: "What release C of the Python reader adds: the declared schedules of Celery beat, APScheduler and Airflow as jobs, why a queue is no job, the services that Python code reaches by an address, the content folders and model files that it reads with the fact shown at, each notebook as a part with its title, and the dashed line from the JavaScript of an app to its Python route, also when the frontend is another App of the same repository. The seventh of eight files on the Python reader. A draft."
tags: [ikarita, spec, python, issue-10]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-24T12:46:01+09:00" }
---

This file is the seventh of eight files on the Python reader (release C).
It needs releases A and B. **Built** on the branch `feat/python-c`
(2026-12-24), as this file says. The code is in
`crates/reader-python/src/` (`jobs.rs`, `reads.rs`, `notebook.rs`,
`parse/jobs.rs`, `parse/collect.rs`, `parse/address.rs`, `parse/reads.rs`)
and in `calls.rs` of the core.

# Jobs from declared schedules (D635, D206)

A schedule counts when its library has a place for it and the time is a
fixed text or number. A loop with `sleep`, and a time that comes from a
variable, do not count.

| Source | One job for each | Kind and word | Label |
| --- | --- | --- | --- |
| Celery beat: `app.conf.beat_schedule = { … }`, `CELERY_BEAT_SCHEDULE` in the settings of Django, `beat_schedule` in a configuration class or file | key with `task` and a fixed `schedule` | `celery-beat`, `Celery schedule` | the key |
| Celery: `sender.add_periodic_task(crontab(…), close.s())` | call | the same | `name=`, else the name of the function |
| APScheduler 3: `scheduler.add_job(f, "cron", hour=3)`, `@scheduler.scheduled_job("interval", minutes=5)`, `CronTrigger(…)`, `CronTrigger.from_crontab("…")` | call or decorator with fixed values; not `date` | `apscheduler-job`, `scheduled job` | `id=` or `name=`, else the name of the function |
| Airflow: `DAG("daily_sales", schedule="@daily")`, `with DAG(…)`, `@dag(schedule=…)`; before Airflow 3 also `schedule_interval` | DAG with a fixed `schedule` that is not `None` | `airflow-dag`, `Airflow DAG` | the id of the DAG |

- **The facts** (27e, D478): `local-schedule`, as the code writes it
  (`crontab(hour=7, minute=30)`, `30.0` as `each 30 s`, `timedelta(days=1)`,
  `@daily`); `schedule-file`; `command` with the name of the task. The
  time zone belongs to the app, so there is no word UTC, unless `timezone`
  is a fixed text beside it: it is then in the fact.
- **The relation `runs`** (exact) goes to the file of the task. Celery names
  a task by its module and function (`orders.tasks.close`), or by the fixed
  `name=` of its decorator. A task that is not on the map gives `jobs whose
  code is not on the map`.
- The schedules with one label are one job, with each time (D679).
- **An Airflow DAG runs the file that makes it.** `@once`, `None` and a list
  of assets are no time (D710). Its tasks and their order
  are in that file, and are no boxes.
- A schedule that code makes (`parse_beat_schedule()` in paperless-ngx,
  `add_job` in a loop) gives the entry `job schedules in code` (27e).
- **No job** (D581): a Celery task, an RQ job, a task of Django 6
  (`django.tasks`) and a `BackgroundTasks` of FastAPI run when code sends
  them. They stay functions of a file, with the word `Celery tasks`, and
  the import of the task shows who sends it. A schedule of GitHub Actions
  stays out (21c).
- `django-celery-beat` keeps its schedules in the database, and a crontab is
  on the server. The map has the general entry of 31f: `cron jobs of the
  server: no file of the repository declares them`.

# Services by address (D636)

The address rule of 22a gets the Python forms:

| Item | Python |
| --- | --- |
| Request names | `get`, `post`, `put`, `patch`, `delete`, `head`, `request`, `stream`, `urlopen`, `Request`, `ws_connect`, `connect` of `websockets` |
| An option of a client | the arguments `base_url`, `api_base`, `endpoint_url`, `server_url` of a call |
| A template | an f-string `f"{BASE}/v1"`, `BASE + "/v1"`, `"%s/v1" % BASE`, `"{}/v1".format(BASE)`, `urljoin(BASE, "/v1")`: the head of the first part |
| A default | `os.getenv("X", "https://…")`, `os.environ.get("X", "https://…")`, `x or "https://…"`, the second argument of `config` and `env` |
| A binding | a name of the function or of the module, a class attribute (`self.BASE`, `Client.BASE`), a default of a parameter; at most 4 names |

- **A default of a field of a settings class** (`api_url: str =
  "https://api.acme.dev"`) counts when a request names
  `settings.api_url` and the reader follows `settings` to that class, as
  D631.
- `get` is also a method of each `dict`. This does no harm: a call counts
  only when its argument is an address.
- A docstring and a comment give no address (22a). The walk runs only for a
  file with `://`.
- Six hosts of the new targets of 32d are rows of the catalog, each checked on
  a page of its owner (22b, D702).
- A property that returns a text is a value, and the value before an `if` is
  the default (D700). A sample (`/your-key`) is no address (D659).
- **The local addresses** of 27c (D441) also come from Python, and so do the
  ports of its programs, when the code has the number (D701).
- `openai.OpenAI(base_url="https://api.acme.dev/v1")` gives the box
  OpenAI by its package and the web address by its option. Both are true:
  the app uses the package to reach another service.

# Content folders and model files (D637)

The rule of 28a, with the Python forms. The core makes the folder, its
facts and `shown at` (D541).

| Item | Python |
| --- | --- |
| Calls | `open(p)` with no mode or a mode with `r`; `Path.read_text`, `read_bytes`, `open`, `iterdir`, `glob`, `rglob`; `os.listdir`, `os.scandir`, `os.walk`; `glob.glob`; `read_csv`, `read_parquet`, `read_json`, `read_excel` of pandas or polars; `load_dataset` with `data_files`; `joblib.load`, `torch.load`, `np.load`, `load_file` of safetensors, `from_pretrained("./…")`; `files("pkg") / "x"` of `importlib.resources` |
| Starts of a path | as 32b, "How a path is read"; `settings.BASE_DIR`, `current_app.root_path`; a plain text starts at the App folder |

- **Prompts are content.** Many AI apps keep them as `prompts/*.md` or
  `.txt`. The folder gets its box, with `12 .md`, and a line from the file
  that reads it.
- **Model files are content too.** `models/` with `1 .onnx, 2 .joblib` is a
  box that says "the trained model is here", and the line says which file
  loads it. A file of Git LFS counts as each other file.
- A folder that the code writes (`open(p, "w")`, `to_csv`) is no content by
  this call. `MEDIA_ROOT`, `STATIC_ROOT`, `logs/`, `tmp/` and `checkpoints/`
  hold data that the app writes.
- `templates/`, `locale/` and `fixtures/` are no content folder: the
  framework reads them (D703).
- A plain path counts only when the repository holds it (D703).
- `shown at` needs the routes of release B.

# Notebooks (D638)

A notebook is a program with text. Today 44 notebooks of one public book
give nothing. In release C, each `.ipynb` of a kept folder is a part:

| Field | Value |
| --- | --- |
| kind, role, word | `python-notebook`, `inside`, `notebook` |
| stable name, label | `python-notebook:<path>`; the name of the file |
| description | its first heading of level 1 and the first paragraph after it; else the first heading or paragraph before its code (D704). All 44 notebooks of the book have a title |
| relations | the imports of its code cells, as a file of its folder (32c): lines to the modules of the App, to services and to content folders |

- **Only `cell_type` and `source` are read**, and the language of
  `metadata`. **An output is never read:** it can hold private data, and it
  is the largest part of the file. A notebook of another language (R,
  Julia) gives nothing.
- A line that starts with `%`, `!` or `?` is a command of IPython. The
  reader replaces it with an empty line. Each code cell is parsed alone, so
  one bad cell costs only that cell.
- **The place** of a relation is its line in the JSON file (D705).
- A notebook gives no route and no job (D706).
- **The hash of the code** (29a) comes from the `source` of the cells only,
  with the rules of 32b for each code cell. So a new run of the notebook
  does not say that the text is old.
- The limit for a notebook is 16 MiB, because outputs hold pictures; the
  sources have the limits of 32e. The hash reads at most 4 MiB (D707).
- Step 5 of the Apps (32a) then also counts a notebook as a code file, with
  the word `Python notebooks` when the App holds more notebooks than
  modules. `.ipynb_checkpoints` starts with a `.` and is left out.
- **A folder `translations` that repeats the notebooks** (one course has 51
  notebooks and 2 805 translated copies) is left out as `built` when it
  holds folders whose names are codes of a language.

# The calls of the JavaScript (D639)

1. **One box.** A `Django project`, a `FastAPI app` and a `Flask app` are
   servers of the JavaScript in their box (22c, case 3, as D421 and D584).
2. **Two boxes, one repository.** `frontend/` calls `/api/v1/items`, and
   `backend/` answers. Neither names the other, so 22c has no server. A new
   case 4 of 22c: a website App with no server of the cases 1 to 3, in a
   repository where **exactly one** other App can answer the path. An App of
   Next.js, Astro or SvelteKit is no such App: its routes are for its own
   pages. The line is there only when a route
   matches the path with one owner (D708). It is dashed (`calls`), as each line
   of 22c.

Case 4 is the most useful line of this release: a repository with React and
FastAPI is common, and without the line the map shows two apps that do not
know each other. The rule is the same for each language of the server, so it
also helps Go, Rust, Rails and Laravel.

- Two Apps that can answer one path give no line, and the entry `calls of a
  website that two or more apps can answer`.
- A route whose first word is no fixed text (`/{path:path}`, `/…/items`) is no
  proof.
- The match of 22c learns the forms `<x>`, `<int:x>` (one segment),
  `<path:x>` and `{x:path}` (the rest), and `*`. A prefix `…` matches
  nothing.
- A frontend that calls a client that a tool writes (`openapi-ts`) keeps
  the path in the written file. That file is mostly left out as
  `generated`, so there is no line: the entry of 22c.

# The order of work

Each slice ends with its own commit and with passing tests.

| # | Slice | Its proof |
| --- | --- | --- |
| 1 | **The jobs** of Celery beat, APScheduler and Airflow | `python-celery-beat`, `python-apscheduler`, `python-airflow` |
| 2 | **The services by address,** the local addresses and the ports | `python-addresses` |
| 3 | **The content folders** and the model files, with `shown at` | `content-python` |
| 4 | **The notebooks** | `python-notebooks` |
| 5 | **The calls of the JavaScript** to an App beside it | `mixed-react-fastapi` |
| 6 | **The routes with a path that no text says** (from release B) | redash |
| 7 | **The end:** the speed test, the real apps, the pictures, the README, the guide, `llms.txt`, 32h and the rows of the other specs | All tests, also the browser suite in three engines |

# The rules that Python shares with PHP

| Rule | In Python | Release |
| --- | --- | --- |
| D656 | a part of a route path that is not a fixed text shows as `…` | B (32f) |
| D657 | the schedules with one label are one job of the App, with each time on its card (D679) | C |
| D658 | a folder with a template that a part shows is no content folder: the core does it for each language | B, C |
| D659 | an address with a sample text (`/your-…`) is none, and a plain path counts only when the repository holds it (D703) | C |

# Examples and tests

**The proof on real apps** (2026-12-24, read only as text):

| App | What | Result |
| --- | --- | --- |
| saleor | 21 schedules of Celery beat | 11 jobs, each with its line; 10 take their time from a name: the entry |
| telemetry-airflow | 49 DAGs with a fixed time | 45 jobs; the code makes the id of the other 4: the entry |
| healthchecks, redash | 57 texts with an address | 34 lines, each from a text of the code; no false line |
| fastbook | 44 notebooks | 44 parts, each with its title |
| khoj | the calls of its website by a fixed path | 44 lines to the routes of FastAPI, each right; 11 calls have no line, because `useSWR` is no request name of 22a |
| redash | 24 routes behind a function | each with its fixed end (D709) |

`python-celery-beat`, `python-apscheduler`, `python-airflow`,
`python-addresses`, `content-python` (with prompts, a CSV file and a model
file), `python-notebooks` (with an output that holds an invented secret:
no expected file has it), and `mixed-react-fastapi` for case 4. Each row of
the tables has a test. The change of case 4 also runs each example of 22c:
no line of today changes. The speed test of 32e gets an address in each
tenth file and 100 notebooks.

# Related

- [Routes and templates](/spec/32f-python-routes-commands.md), [the decisions](/spec/32h-python-decisions.md)
- [The jobs](/spec/21c-jobs.md), [the addresses](/spec/22a-addresses.md)
- [Content folders](/spec/28a-content-and-static-folders.md)
- [Websites, APIs and pages](/spec/22c-website-api-pages.md)
