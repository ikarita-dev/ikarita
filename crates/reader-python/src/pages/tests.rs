use crate::routes::tests::items;

fn pages(files: &[(&str, &str)]) -> Vec<String> {
    let mut found = items(files);
    found.retain(|item| !item.starts_with("ANY") && !item.starts_with("GET"));
    found
}

#[test]
fn the_templates_of_django() {
    let found = pages(&[
        (
            "site/settings.py",
            "from pathlib import Path\nBASE = Path(__file__).parent.parent\nROOT_URLCONF = 'site.urls'\nTEMPLATES = [{'DIRS': [BASE / 'html'], 'APP_DIRS': True}]\n",
        ),
        (
            "site/urls.py",
            "from django.views.generic import TemplateView\nurlpatterns = [path('a', cached(TemplateView.as_view(template_name='about.html')))]\n",
        ),
        ("html/about.html", ""),
        ("html/shop/both.html", ""),
        ("shop/templates/shop/both.html", ""),
        ("shop/templates/shop/order_list.html", ""),
        ("shop/templates/shop/order_form.html", ""),
        ("shop/templates/shop/order_detail.html", ""),
        ("shop/models/__init__.py", "from .order import Order\n"),
        ("shop/models/order.py", "class Order(Model): pass\n"),
        (
            "shop/views.py",
            "from django.shortcuts import render as show\nfrom django.template import loader\nfrom django.views.generic import *\nfrom .models import Order\ndef a(request, name):\n    show(request, ['shop/none.html', 'shop/both.html'])\n    render(request, 'shop/order_list.html')\n    loader.get_template('admin/base.html')\n    show(request, name)\n    show(request, 'shop/' + name)\nclass L(ListView):\n    model = Order\nclass E(UpdateView):\n    model = Order\n    template_name = 'about.html'\n",
        ),
    ]);
    assert_eq!(
        found,
        [
            "about.html shop/views.py",
            "shop/both.html shop/views.py",
            "shop/order_list.html shop/views.py",
            "about.html site/urls.py",
            "? views with a name that is not a fixed text shop/views.py:9",
        ]
    );
}

#[test]
fn the_templates_of_flask_and_fastapi() {
    let found = pages(&[
        (
            "notes/__init__.py",
            "from flask import Flask\napp = Flask(__name__)\n",
        ),
        (
            "notes/admin/views.py",
            "from flask import Blueprint, render_template\nbp = Blueprint('admin', __name__, template_folder='html')\ndef a():\n    render_template('own.html')\n    return render_template('base.html', x=1)\n",
        ),
        ("notes/templates/base.html", ""),
        ("notes/admin/html/own.html", ""),
        (
            "api/web.py",
            "from fastapi.templating import Jinja2Templates\nt = Jinja2Templates(directory='api/pages')\ndef a(request):\n    t.TemplateResponse(request, 'item.html', {})\n    t.TemplateResponse('old.html', {'request': request})\n    t.TemplateResponse(request=request, name='named.html')\n    other.TemplateResponse(request, 'item.html')\n",
        ),
        ("api/pages/item.html", ""),
        ("api/pages/old.html", ""),
        ("api/pages/named.html", ""),
    ]);
    assert_eq!(
        found,
        [
            "item.html api/web.py",
            "named.html api/web.py",
            "old.html api/web.py",
            "base.html notes/admin/views.py",
            "own.html notes/admin/views.py",
        ]
    );
}

#[test]
fn the_pages_of_streamlit() {
    let found = pages(&[
        (
            "desk/app.py",
            "import streamlit as st\npage = st.navigation([st.Page('home.py', default=True), st.Page('sub/b.py', url_path='best'), st.Page(show), st.Page('gone.py')])\n",
        ),
        ("desk/home.py", "x = 1\n"),
        ("desk/sub/b.py", "x = 1\n"),
        ("desk/pages/1_📈_Sales_of day.py", "x = 1\n"),
        ("desk/pages/2024.py", "x = 1\n"),
        ("shop/pages/views.py", "x = 1\n"),
        ("shop/app.py", "x = 1\n"),
    ]);
    assert_eq!(
        found,
        [
            "/ desk/home.py",
            "/📈_Sales_of_day desk/pages/1_📈_Sales_of day.py",
            "/2024 desk/pages/2024.py",
            "/best desk/sub/b.py",
        ]
    );
}
