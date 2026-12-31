//! Which file hands an address on, and which one only names a table or a type
//! (33i, "Python").

use ikarita_model::Facts;

use super::{facts_in, facts_of};

fn passes(facts: &Facts) -> Vec<String> {
    let all = facts.passes.iter();
    all.map(|own| format!("{} > {} {}", own.from, own.to, own.path))
        .collect()
}

fn types(facts: &Facts) -> Vec<String> {
    let all = facts.only_types.iter();
    all.map(|own| format!("{}:{}", own.path, own.line.unwrap_or(0)))
        .collect()
}

#[test]
fn a_router_in_a_router_has_each_file_of_the_way() {
    // The app gets its routers in a function of another file.
    let facts = facts_of(&[
        ("Dockerfile", "CMD [\"uvicorn\", \"shop.main:app\"]\n"),
        ("shop/__init__.py", ""),
        (
            "shop/main.py",
            "from fastapi import FastAPI\nfrom shop.setup import add\napp = FastAPI()\nadd(app)\n@app.get('/up')\ndef up():\n    return 1\n",
        ),
        (
            "shop/setup.py",
            "from shop.api import router\ndef add(app):\n    app.include_router(router, prefix='/api')\n",
        ),
        (
            "shop/api.py",
            "from fastapi import APIRouter\nfrom shop import bikes\nrouter = APIRouter()\nrouter.include_router(bikes.router, prefix='/bikes')\n",
        ),
        (
            "shop/bikes.py",
            "from fastapi import APIRouter\nrouter = APIRouter()\n@router.get('/all')\ndef all():\n    return []\n",
        ),
    ]);
    assert_eq!(
        passes(&facts),
        [
            "shop/api.py > shop/bikes.py /api/bikes/all",
            "shop/main.py > shop/setup.py /api/bikes/all",
            "shop/setup.py > shop/api.py /api/bikes/all",
        ]
    );
}

#[test]
fn an_include_in_an_include_has_each_file_of_the_way() {
    let facts = facts_in(&[
        ("requirements.txt", "django\n"),
        ("site/settings.py", "ROOT_URLCONF = 'site.urls'\n"),
        (
            "site/urls.py",
            "from django.urls import include, path\nurlpatterns = [path('api/', include('stock.urls'))]\n",
        ),
        ("stock/__init__.py", ""),
        (
            "stock/urls.py",
            "from django.urls import path\nfrom stock import views\nurlpatterns = [path('all', views.all)]\n",
        ),
        ("stock/views.py", "def all(request):\n    return None\n"),
    ]);
    assert_eq!(
        passes(&facts),
        [
            "site/urls.py > stock/urls.py /api/all",
            "stock/urls.py > stock/views.py /api/all",
        ]
    );
}

#[test]
fn a_file_that_only_names_a_query_or_an_error_asks_nothing() {
    let view = "def home(request):\n    return None\n";
    let facts = facts_in(&[
        ("requirements.txt", "django\npsycopg2\n"),
        ("site/settings.py", "ROOT_URLCONF = 'site.urls'\n"),
        (
            "site/urls.py",
            "from django.urls import path\nfrom stock import views\nurlpatterns = [path('home', views.home)]\n",
        ),
        ("stock/__init__.py", ""),
        (
            "stock/models.py",
            "from django.db import models\nclass Shop(models.Model):\n    name = models.CharField(max_length=9)\n",
        ),
        ("stock/views.py", view),
        (
            "stock/apps.py",
            "from django.db.models.signals import post_save\npost_save.connect(print)\n",
        ),
        (
            "stock/lock.py",
            "from django.db.models import Q\nfrom django.db import transaction\ntransaction.atomic(Q)\n",
        ),
        (
            "stock/fail.py",
            "import psycopg2\ndef run():\n    try:\n        pass\n    except psycopg2.OperationalError:\n        pass\n",
        ),
        (
            "stock/open.py",
            "import psycopg2\ndef run():\n    return psycopg2.connect('x')\n",
        ),
        (
            "stock/rows.py",
            "from psycopg2.extensions import connection\ndef rows(own: connection):\n    return own.cursor()\n",
        ),
    ]);
    assert_eq!(types(&facts), ["stock/apps.py:1", "stock/fail.py:1"]);
    let tables = facts.model_tables.iter();
    let tables: Vec<_> = tables.map(|own| (&*own.path, &*own.table)).collect();
    assert_eq!(tables, [("stock/models.py", "stock_shop")]);
}
