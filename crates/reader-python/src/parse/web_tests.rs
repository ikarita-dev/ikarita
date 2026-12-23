use super::expr::{Expr, HOLE};
use super::tests::read;
use super::web::{Act, Set};

fn text(value: &str) -> Expr {
    Expr::Text(value.to_owned())
}

fn name(value: &str) -> Expr {
    Expr::Name(value.to_owned())
}

fn set<'f>(sets: &'f [Set], name: &str) -> Vec<&'f Set> {
    sets.iter().filter(|set| set.name == name).collect()
}

fn def(act: &Act) -> (&str, Option<(&str, u32)>) {
    let def = act.def.as_ref().map(|(name, line)| (name.as_str(), *line));
    (act.call.name.as_str(), def)
}

#[test]
fn a_decorator_keeps_its_call_and_its_function() {
    let file = read(
        "from fastapi import APIRouter\nfrom .core import app\nrouter = APIRouter(prefix='/orders')\n@router.get('/{id}', tags=['x'])\n@cached\nasync def show(id): pass\n@app.api_route(f'/{{a}}/{router.prefix}', methods=['GET', 'POST'])\ndef both(): pass\n",
    );
    assert_eq!(
        file.web.acts.iter().map(def).collect::<Vec<_>>(),
        [
            ("router.get", Some(("show", 6))),
            (".core.app.api_route", Some(("both", 8))),
        ]
    );
    let first = &file.web.acts[0].call;
    assert_eq!((first.object(), first.last()), ("router", "get"));
    assert_eq!(first.at(0, &["path"]), Some(&text("/{id}")));
    let second = &file.web.acts[1].call;
    assert_eq!(
        second.args,
        [Expr::Join(vec![text("/{a}/"), name("router.prefix")])]
    );
    assert_eq!(
        second.of(&["methods"]),
        Some(&Expr::List(vec![text("GET"), text("POST")]))
    );
    let made = set(&file.web.sets, "router");
    assert!(matches!(&made[0].value, Expr::Call(call) if call.name == "fastapi.APIRouter"));
}

#[test]
fn the_routes_of_django_stay_a_tree() {
    let file = read(
        "from django.urls import include, path\nfrom . import views\nprefix = ''\nif X:\n    prefix = 'a/'\nurlpatterns = [\n    path(prefix + 'b/', views.show),\n    path('c/', cache_page(60)(views.List.as_view(template_name='c.html'))),\n    path('d/', include('shop.urls')),\n    *more,\n] + other\nurlpatterns += [path('e/', lambda r: r)]\nurlpatterns.append(path('f/', views.f))\nwords = ['a', 'b']\n",
    );
    let prefix = set(&file.web.sets, "prefix");
    assert_eq!(
        prefix
            .iter()
            .map(|set| (set.choice, set.line))
            .collect::<Vec<_>>(),
        [(false, 3), (true, 5)]
    );
    let lists = set(&file.web.sets, "urlpatterns");
    assert_eq!(
        lists
            .iter()
            .map(|set| (set.add, set.line))
            .collect::<Vec<_>>(),
        [(false, 6), (true, 12), (true, 13)]
    );
    let Expr::Join(parts) = &lists[0].value else {
        panic!("a join");
    };
    assert_eq!(parts[1], name("other"));
    let items = parts[0].items();
    assert_eq!(items.len(), 4);
    let Expr::Call(first) = &items[0] else {
        panic!("a call");
    };
    assert_eq!(first.name, "django.urls.path");
    assert_eq!(
        first.args,
        [
            Expr::Join(vec![name("prefix"), text("b/")]),
            name(".views.show")
        ]
    );
    let Expr::Call(second) = &items[1] else {
        panic!("a call");
    };
    let Expr::Call(wrapped) = &second.args[1] else {
        panic!("a call of a call");
    };
    assert!(matches!(&wrapped.on, Some(Expr::Call(call)) if call.name == "cache_page"));
    assert_eq!(items[3], Expr::Star(Box::new(name("more"))));
    assert!(set(&file.web.sets, "words").is_empty());
}

#[test]
fn the_methods_and_the_fields_of_a_class() {
    let file = read(
        "class Orders(ListView):\n    model = models.Order\n    template_name = 'o.html'\n    size = 3\n    def get(self): pass\n    @action(detail=True, methods=['post'])\n    def close(self): pass\n    @close.mapping.delete\n    def undo(self): pass\n@require_POST\ndef add(r): pass\n",
    );
    let class = &file.classes[0];
    let methods: Vec<_> = class
        .methods
        .iter()
        .map(|m| (m.name.as_str(), m.line, m.decorators.len()))
        .collect();
    assert_eq!(methods, [("get", 5, 0), ("close", 7, 1), ("undo", 9, 1)]);
    assert_eq!(
        class.fields,
        [
            ("model".to_owned(), name("models.Order")),
            ("template_name".to_owned(), text("o.html")),
        ]
    );
    let add = &file.web.functions[0];
    assert_eq!((add.name.as_str(), add.line), ("add", 11));
    assert_eq!(add.decorators[0].name, "require_POST");
}

#[test]
fn a_parameter_a_loop_and_a_template() {
    let file = read(
        "from fastapi import FastAPI\nfrom . import a, b\ndef setup(app: FastAPI):\n    for r in (a.router, b.router):\n        app.include_router(r, prefix='/x')\n    return render(request, 'p.html', {})\n",
    );
    assert_eq!(set(&file.web.sets, "app")[0].line, 3);
    assert_eq!(
        set(&file.web.sets, "r")[0].value,
        Expr::Each(Box::new(Expr::List(vec![
            name(".a.router"),
            name(".b.router")
        ])))
    );
    assert_eq!(def(&file.web.acts[0]), ("app.include_router", None));
    assert_eq!(file.web.shown[0].names, [text("p.html")]);
}

#[test]
fn deep_and_long_code_stops() {
    // Expressions inside more than 24 others are not read.
    let deep = format!(
        "urlpatterns = {}path('a', b){}\n",
        "[".repeat(80),
        "]".repeat(80)
    );
    assert_eq!(read(&deep).web.sets.len(), 1);
    let many = format!("urlpatterns = [{}]\n", "path('a', b), ".repeat(30_000));
    let file = read(&many);
    assert_eq!(file.web.sets[0].value.items().len(), 30_000);
    assert!(
        !file.web.sets[0].value.items()[29_999]
            .text()
            .is_some_and(|t| t.contains(HOLE))
    );
}
