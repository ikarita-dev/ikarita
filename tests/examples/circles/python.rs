//! FastAPI and Django.

use super::{Files, SIZE, add, after, each, ends_with, others};

#[test]
fn routers_texts_and_classes_that_use_each_other_in_fastapi() {
    let mut files = Files::new();
    add(&mut files, "requirements.txt", "fastapi\n");
    let mut text = "from fastapi import FastAPI, APIRouter, Depends\nimport sqlite3\nconn = sqlite3.connect('a.db')\napp = FastAPI()\n".to_owned();
    text += &each(|own| format!("r{own} = APIRouter()\n"));
    for own in 0..SIZE {
        text += &fastapi_of(own);
    }
    text += "app.include_router(r0)\nput0(app, app)\n";
    add(&mut files, "main.py", text);
    ends_with("fastapi", &files, "/a1");
}

fn fastapi_of(own: usize) -> String {
    let (near, far) = (after(own, 1), after(own, 2));
    let holds = others(own, "", |other| {
        format!("r{own}.include_router(r{other}, prefix='/x{other}')\n")
    });
    let texts = others(own, "", |other| {
        format!("    if x == {other}:\n        return 'a' + s{other}(x)\n")
    });
    let gives = others(own, "", |other| {
        format!("    if x == {other}:\n        return f{other}(x)\n")
    });
    let puts = others(own, "", |other| {
        format!("    put{other}(app, x)\n    put{other}(x, app)\n")
    });
    let values: String = (1..4)
        .map(|step| {
            let other = after(own, step);
            format!("V{own} = V{other}\nL{own} = [L{other}, L{other}[0]]\nL{own} = L{other}[1:]\n")
        })
        .collect();
    let bases = others(own, ", ", |other| format!("K{other}"));
    let fields = each(|other| {
        let (near, far) = (after(other, 1), after(other, 2));
        format!(
            "        self.p{other} = self.p{near} or self.p{far} or K{other}(x)\n    def m{other}(self) -> 'K{other}':\n        return self.m{near}() or self.p{other}.m{far}()\n    def n{other}(self):\n"
        )
    });
    format!(
        "{holds}def s{own}(x):\n{texts}    return s{near}(x)\ndef f{own}(x):\n{gives}    return f{near}(x)\ndef put{own}(app, x):\n{puts}    x.include_router(r{own})\n{values}class K{own}({bases}):\n    def __init__(self, x: 'K{far}'):\n{fields}        pass\n@app.get('/a{own}')\n@r{own}.get('/r{own}')\ndef h{own}(d=Depends(f{own}), k: K{own} = Depends()):\n    conn.execute(s{own}(1))\n    conn.execute(V{own})\n    f{own}(1).execute('select 1')\n    k.missing().x()\n    k.m1().m2()\n    L{own}[d](1)\n    for x in L{own}:\n        conn.execute(x)\n"
    )
}

#[test]
fn apps_queries_and_views_that_use_each_other_in_django() {
    let mut files = Files::new();
    add(&mut files, "requirements.txt", "django==5.0\n");
    add(
        &mut files,
        "manage.py",
        "import os\nos.environ.setdefault('DJANGO_SETTINGS_MODULE', 'shop.settings')\n",
    );
    add(&mut files, "shop/__init__.py", "");
    add(
        &mut files,
        "shop/settings.py",
        format!(
            "ROOT_URLCONF = 'shop.urls'\nINSTALLED_APPS = [{}]\n",
            each(|own| format!("'a{own}', "))
        ),
    );
    let includes = each(|own| format!("path('a{own}/', include('a{own}.urls')), "));
    add(
        &mut files,
        "shop/urls.py",
        format!("from django.urls import path, include\nurlpatterns = [{includes}]\n"),
    );
    for own in 0..SIZE {
        add(&mut files, format!("a{own}/__init__.py"), "");
        add(
            &mut files,
            format!("a{own}/urls.py"),
            format!(
                "from django.urls import path, include\nfrom . import views\nurlpatterns = [path('v/', views.V{own}.as_view()), path('f/', views.f{own}), {includes}]\n"
            ),
        );
        add(&mut files, format!("a{own}/models.py"), models_of(own));
        add(&mut files, format!("a{own}/views.py"), views_of(own));
        add(
            &mut files,
            format!("a{own}/templates/t{own}.html"),
            format!(
                "{{% extends \"t{}.html\" %}}{}",
                after(own, 1),
                each(|other| format!("{{% include \"t{other}.html\" %}}\n"))
            ),
        );
    }
    ends_with("django", &files, "a1/views.py");
}

fn models_of(own: usize) -> String {
    let imports = others(own, "", |other| format!("from a{other}.models import *\n"));
    let queries = each(|other| {
        let (near, far) = (after(other, 1), after(other, 2));
        format!(
            "    def g{other}(self):\n        return self.g{near}().filter(a=1).g{far}() or self.g{far}()\n"
        )
    });
    let fields = each(|other| {
        let (near, far) = (after(other, 1), after(other, 2));
        format!(
            "    r{other} = models.ForeignKey('a{other}.M{other}', on_delete=1)\n    @property\n    def v{other}(self):\n        self.r{other}.save()\n        return self.r{other}.v{near} or self.v{far}.r{other}\n"
        )
    });
    format!(
        "from django.db import models\n{imports}class G{own}(models.QuerySet):\n{queries}class M{own}(models.Model):\n    objects = G{own}.as_manager()\n{fields}"
    )
}

fn views_of(own: usize) -> String {
    let (near, far) = (after(own, 1), after(own, 2));
    let imports = each(|other| {
        format!(
            "from a{other}.models import M{other}\nfrom a{other}.views import V{other}, f{other}, q{other}\n"
        )
    });
    let methods = each(|other| {
        let (near, far) = (after(other, 1), after(other, 2));
        format!(
            "    def s{other}(self):\n        self.p{other} = self.p{near} or self.p{far} or self.s{near}()\n        return self.p{other} or self.s{far}()\n"
        )
    });
    let calls = each(|other| format!("    f{other}(request)\n"));
    format!(
        "from django.shortcuts import render\nfrom django.views.generic import ListView\n{imports}def q{own}(x):\n    a = q{near}(x)\n    return a or q{far}(a).filter(a=1) or M{own}.objects.g1()\nclass V{own}(V{near}, V{far}, ListView):\n    queryset = q{own}(1)\n    template_name = 't{own}.html'\n{methods}    def get_queryset(self):\n        return self.s1().update(a=1)\ndef f{own}(request):\n    q{own}(M{own}.objects.all()).update(a=1)\n{calls}    return render(request, 't{own}.html')\n"
    )
}
