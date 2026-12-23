---
type: Spec
title: "ikarita spec 32d — the Python reader: services, AI work, the database engine and variables"
description: "The facts of the Python reader for the catalog join: the packages of a manifest and the imports of a package, the new ecosystem pypi with the import name as lib, the services of AWS from the name in the call, the AI services and the vector databases, what AI and data code shows on the map, the one database engine of an app (Django settings, the scheme of a fixed address, one driver, .env.example, a default with a note), the variables also of pydantic settings, and the first rows. The fourth of eight files on the Python reader. A draft."
tags: [ikarita, spec, python, issue-10, catalog]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-24T00:41:02+09:00" }
---

This file is the fourth of eight files on the Python reader (release A).
It answers "which services and which database does this app use, and which
file talks to each one?".

# Packages

The reader gives `PackageFact`s (21a) with the new ecosystem `pypi`
(D624).

| Kind | From | Fact |
| --- | --- | --- |
| Declared | the App | each package of the dependencies of the manifest (32a), with its version text; `place` = its line |
| Used | the file | an import whose dotted name is the `lib` of a `pypi` row, or starts with it and a `.`, and that finds no file of the repository |

- **The name of a package is normalized** (lowercase; each run of `-`, `_`
  and `.` is one `-`): `PyMySQL`, `pymysql`.
- **The column `lib` holds the name of the import**, on each row, because
  it often differs from the package: `psycopg2-binary` → `psycopg2`,
  `google-genai` → `google.genai`. The author read it from the wheel of
  each package on pypi.org (2026-12-24).
- **An import counts with no manifest** (D624). A folder of scripts
  declares nothing, and `import stripe` with no `stripe.py` in the
  repository is still a proof. `manifest` of the fact is then the file.
  When two rows have one `lib`, the declared package wins, else the first
  row.
- Development groups (`[dependency-groups]`, `group.dev` of Poetry,
  `requirements-dev.txt`, and each file whose name holds `dev`, `test`,
  `docs` or `lint`) give no declared fact (D35).
- `optional-dependencies` count as declared: an app often puts its
  database there (`paperless` has `postgres` and `mariadb`). They say
  nothing about the engine ("The engine", below).
- `variants` holds the extras of the dependency, in byte order:
  `celery[redis]` → `redis`, `django-storages[s3]` → `s3`.

## The services of AWS

`boto3` reaches each service of AWS, and the call names it:
`boto3.client("s3")`, `session.resource("sqs")`, `aioboto3` the same. The
reader gives the fixed text of the first argument as a variant of the used
fact, from the file with the call. The rows of `boto3` have a `variant`
(`s3`, `ses`, `sesv2`, `sqs`), as `aws/aws-sdk-php` (D572). With no such
call there is no relation. A name with no row (`sts`, `ec2`) gives
nothing.

# AI and data work (D625)

Many Python repositories are AI or data work. A person asks: which model
service does it call, where does it keep its vectors, which file holds the
prompt code, what is trained here? The map answers with the parts that it
has:

| Question | The answer on the map | Release |
| --- | --- | --- |
| Which AI service does the app call, and from where? | A box for each service (OpenAI, Anthropic, Google Gemini, Mistral AI, Cohere, Groq, Hugging Face, Ollama), with a line from the file. The packages of LangChain for one service (`langchain-openai`) count | A |
| Where are the vectors? | A data box: Chroma, Qdrant, Pinecone, Weaviate, Milvus, LanceDB; `pgvector` is PostgreSQL | A |
| Where are the experiments? | A box for Weights & Biases and for MLflow | A |
| What kind of work is this? | The tags `torch`, `transformers`, `langchain`, `scikit-learn`, `pandas` | A |
| Which tools can a model call? | The MCP tools of a server | B |
| Which data and which model files does it read? | A content folder, with `files`: `2 .safetensors, 1 .json` | C |
| What does each notebook show? | A part for each notebook, with its title | C |

- **No row for a library that reaches many services** (21b, rule 1):
  `litellm`, `langchain`, `langgraph`, `llama-index`, `transformers`. The
  configuration chooses the service. They are tags.
- **`from_pretrained("org/name")` gives a used fact for Hugging Face** when
  its first argument is a fixed text with one `/` or with none and no `.`
  at its start, and the file imports `transformers`, `diffusers`,
  `sentence_transformers` or `tokenizers`: the call downloads the model.
  These four packages have a row with the variant `from-pretrained`.
- **The name of a model** (`model="…"`) is not on the map in these
  releases. It would help, but it is the same need in each language, so it
  needs one rule for all readers (32h, "Out of scope").

# The engine of the database (D626)

As D573: one engine for each app, never a box for each possible one. These
packages have one virtual row for each engine as `variant`:

| Package | `lib` | A file that uses the database imports |
| --- | --- | --- |
| `django` | `django.db` | `django.db`, `django.contrib.gis.db`, or it names a model base of Django |
| `sqlalchemy`, `flask-sqlalchemy`, `sqlmodel` | `sqlalchemy`, `flask_sqlalchemy`, `sqlmodel` | these names |
| `peewee`, `tortoise-orm` | `peewee`, `tortoise` | these names |

The engine comes from the first step that gives one:

1. **A fixed text in the configuration of Django:** `ENGINE` of
   `DATABASES["default"]`, in the settings module that `manage.py` names,
   then in the modules that it takes with `*`. The last segment decides:
   `postgresql`, `postgis`, `mysql`, `sqlite3`, `spatialite`, `oracle`,
   `mssql`.
2. **The scheme of a fixed address:** the text before `://` or `+` in the
   first argument of `create_engine`, `create_async_engine`,
   `URL.create`; in `SQLALCHEMY_DATABASE_URI`; the type `PostgresDsn` or
   `MySQLDsn` of a field of pydantic settings. The FastAPI template has
   only this last form (`DATABASE_URL: PostgresDsn`).
3. **One driver** in the dependencies (not in the optional ones): the
   packages of the database rows below. Two drivers of two engines give no
   answer here.
4. **`.env.example`** in the App folder: the lines `DATABASE_URL=`,
   `SQLALCHEMY_DATABASE_URI=` and `DB_ENGINE=`, as D573. The reader keeps
   one word from its fixed list, and nothing else. It never opens `.env`.
5. **A default:** `os.getenv("DATABASE_URL", "sqlite:///app.db")`,
   `dj_database_url.config(default="postgres://…")`, `env.db(default=…)`,
   `Config("…", default=…)`.

- **A connection string is never kept** (D301). In steps 2, 4 and 5 the
  reader looks at the letters before `://` or `+`, compares them with a
  fixed list, and drops the string. saleor has a default address with a
  user and a password: the map gets only the word PostgreSQL.
- **Several values in one settings file.** healthchecks sets `sqlite3`
  first, then `postgresql` and `mysql` inside `if os.getenv("DB") == …`.
  The assignment outside each `if` is the default, and it gets the note.
- **Steps 4 and 5, and step 1 with an `if`, are a default, not a proof.** The
  card says `default of shop/settings.py: the environment can choose
  another engine` (the fact `default-of` of D573).
- With no step: the entry `database packages that do not name their
  engine` (21a).
- **`sqlite3` of Python** is a row too, with no manifest: a file with
  `import sqlite3` uses SQLite. It is a second box beside the engine of
  the app only when the engine is another one.
- A second database of `DATABASES` (`replica`) gives nothing: it is mostly
  the same engine.

# Variables (D627)

A `VariableFact` (21a) for each fixed name in:

| Form | Name |
| --- | --- |
| `os.environ["X"]`, `os.environ.get("X")`, `os.getenv("X")`, also with `from os import environ, getenv` | `X` |
| `env("X")`, `env.str("X")`, `env.bool("X")` and the other methods of an `Env()` of `environ` | `X` |
| `config("X")` of `decouple`; `Config()("X")` of `starlette` | `X` |
| a field of a class whose base is `BaseSettings` (`pydantic_settings`) | the `env_prefix` of its `model_config` and the name of the field, in capitals; a fixed `alias` or `validation_alias` wins |

The last form matters: the settings of a FastAPI app name each variable as
a field, and no line of code has the text `STRIPE_SECRET_KEY`. `from` is the
file, also in a settings file, because it is a part here. A name that is
not fixed gives the entry of 21a.

# The first rows

Each package below is on pypi.org (2026-12-24). The name after `→` is the
import; with none, it is the name of the package with `_`.

## Rows for targets that exist

| Target | Packages |
| --- | --- |
| `stripe`, `paddle`, `paypal` | `stripe`; `paddle-python-sdk` → `paddle_billing`; `paypal-server-sdk` → `paypalserversdk` |
| `resend`, `sendgrid`, `postmark`, `mailgun` | `resend`; `sendgrid`; `postmarker`; `mailgun` |
| `amazon-ses`, `s3`, `amazon-sqs` | `boto3`, `aioboto3` with `ses`, `sesv2`; `s3`; `sqs`. For `s3` also `minio`, `s3fs`, and `django-storages` → `storages` with the extra `s3` or `boto3` |
| `google-cloud-storage`, `azure-blob-storage` | `google-cloud-storage` → `google.cloud.storage`, `gcsfs`, `django-storages` with `google`; `azure-storage-blob` → `azure.storage.blob`, `django-storages` with `azure` |
| `twilio`, `vonage` | `twilio`; `vonage` |
| `openai`, `anthropic` | `openai`, `langchain-openai`; `anthropic`, `langchain-anthropic` |
| `google-gemini` | `google-genai` → `google.genai`; `google-generativeai` → `google.generativeai`; `langchain-google-genai` |
| `mistral`, `cohere`, `groq`, `replicate` | `mistralai`, `langchain-mistralai`; `cohere`, `langchain-cohere`; `groq`, `langchain-groq`; `replicate` |
| `hugging-face` | `huggingface-hub`, `langchain-huggingface`; the four packages of `from_pretrained` |
| `cloudinary`, `supabase`, `firebase` | `cloudinary`; `supabase`; `firebase-admin` |
| `clerk`, `auth0`, `workos` | `clerk-backend-api`; `auth0-python` → `auth0`; `workos` |
| `sentry`, `bugsnag`, `rollbar` | `sentry-sdk`; `bugsnag`; `rollbar` |
| `posthog`, `segment`, `mixpanel`, `amplitude` | `posthog`; `segment-analytics-python` → `segment.analytics`; `mixpanel`; `amplitude-analytics` → `amplitude` |
| `algolia`, `meilisearch`, `typesense`, `elasticsearch` | `algoliasearch`; `meilisearch`; `typesense`; `elasticsearch` |
| `rabbitmq`, `kafka` | `pika`, `aio-pika`; `kafka-python` → `kafka`, `confluent-kafka`, `aiokafka` |
| `qstash`, `inngest`, `pusher`, `ably` | `qstash`; `inngest`; `pusher`; `ably` |
| `slack`, `telegram`, `github`, `google` | `slack-sdk`, `slack-bolt`; `python-telegram-bot` → `telegram`, `aiogram`; `pygithub` → `github`; `google-api-python-client` → `googleapiclient` |
| `postgresql` | `psycopg`, `psycopg2` and `psycopg2-binary` → `psycopg2`, `asyncpg`, `pg8000`, `pgvector` |
| `mysql` | `mysqlclient` → `MySQLdb`, `pymysql`, `mysql-connector-python` → `mysql.connector`, `aiomysql`, `asyncmy` |
| `sqlite`, `libsql`, `sql-server` | `sqlite3` (Python), `aiosqlite`; `libsql`, `libsql-client`; `pymssql` |
| `mongodb` | `pymongo`, `motor`, `beanie`, `mongoengine` |
| `redis` | `redis`, `django-redis`, `upstash-redis`, `rq`, `channels-redis`; `celery` with the extra `redis` |

## New targets

| id | Role | Name | Word | Prefixes | Packages |
| --- | --- | --- | --- | --- | --- |
| `ollama` | outside | Ollama | AI service | `OLLAMA_` | `ollama`, `langchain-ollama` |
| `weights-and-biases` | outside | Weights & Biases | experiment tracking | `WANDB_` | `wandb` |
| `mlflow` | outside | MLflow | experiment tracking | `MLFLOW_` | `mlflow` |
| `chroma` | data | Chroma | Chroma database | `CHROMA_` | `chromadb`, `langchain-chroma` |
| `qdrant` | data | Qdrant | Qdrant database | `QDRANT_` | `qdrant-client`, `langchain-qdrant` |
| `pinecone` | data | Pinecone | Pinecone database | `PINECONE_` | `pinecone`, `langchain-pinecone` |
| `weaviate` | data | Weaviate | Weaviate database | `WEAVIATE_` | `weaviate-client` → `weaviate` |
| `milvus` | data | Milvus | Milvus database | `MILVUS_` | `pymilvus` |
| `lancedb` | data | LanceDB | LanceDB database | `LANCEDB_` | `lancedb` |
| `opensearch` | outside | OpenSearch | search service | `OPENSEARCH_` | `opensearch-py` → `opensearchpy` |
| `duckdb` | data | DuckDB | DuckDB database | `DUCKDB_` | `duckdb` |
| `clickhouse` | data | ClickHouse | ClickHouse database | `CLICKHOUSE_` | `clickhouse-connect`, `clickhouse-driver` |
| `snowflake` | data | Snowflake | Snowflake database | `SNOWFLAKE_` | `snowflake-connector-python` → `snowflake.connector` |
| `bigquery` | data | BigQuery | BigQuery database | `BIGQUERY_` | `google-cloud-bigquery` → `google.cloud.bigquery` |
| `neo4j` | data | Neo4j | Neo4j database | `NEO4J_` | `neo4j` |
| `oracle` | data | Oracle Database | Oracle database | `ORACLE_` | `oracledb`, `cx-oracle` → `cx_Oracle`, and `django` with `oracle` |

- `experiment tracking` is a new word of the closed list (21b).
- **A vector database is data**, not a search service: the app writes its
  own rows there, as in PostgreSQL. A person looks for it with the data.
- A new target also serves npm. A row of npm for it (`@qdrant/js-client-rest`,
  `chromadb`) is a small later change, not part of this reader.

**No row:** `requests`, `httpx`, `aiohttp` (general clients); `pyodbc`
(several engines); `sqlalchemy` with no engine (target `-`); `celery` with
no extra; `django-allauth`, `authlib` (the configuration chooses the
service); `django-anymail` with no extra; `litellm`; `faiss`, `numpy`,
`pandas`, `torch` (libraries inside the program); `google-auth`,
`azure-identity`.

# Related

- [The Apps](/spec/32a-python-reader.md), [the relations](/spec/32c-python-relations.md)
- [Services and databases](/spec/21a-services-databases.md), [the catalog](/spec/21b-catalog.md)
- [The addresses of release C](/spec/32g-python-jobs-addresses.md)
