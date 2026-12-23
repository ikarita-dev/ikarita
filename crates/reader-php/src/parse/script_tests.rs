use super::value::{Base, Root, Value};
use super::{PhpFile, PhpParser, Script};

fn script(source: &str) -> Script {
    PhpParser::new().expect("parser").script(source)
}

fn code(source: &str) -> PhpFile {
    PhpParser::new().expect("parser").code(source)
}

/// The chain as one line: its start and the names of its calls.
fn line(value: &Value) -> String {
    let Value::Chain(chain) = value else {
        return format!("{value:?}");
    };
    let base = match &chain.base {
        Base::Class(name) => format!("{name}::"),
        Base::Var(name) => format!("${name}->"),
        Base::New(name) => format!("new {name}->"),
        Base::Free => String::new(),
        Base::Other => "?->".to_owned(),
    };
    let names: Vec<&str> = chain.links.iter().map(|link| link.name.as_str()).collect();
    format!("{base}{}", names.join("->"))
}

#[test]
fn the_calls_of_a_route_file_with_their_chains_and_closures() {
    let script = script(
        "<?php\nnamespace App;\nuse Illuminate\\Support\\Facades\\Route;\nuse App\\Http as H;\n\nRoute::get('/a', [H\\Orders::class, 'show'])->name('a');\nif ($x) {\n    $routes->scope('/p', function ($routes) {\n        $routes->connect('/q');\n        require __DIR__ . '/more.php';\n    });\n}\n$this->router->post('b', fn () => view('x'));\n",
    );
    assert!(!script.partial);
    assert_eq!(
        script.body.iter().map(line).collect::<Vec<_>>(),
        [
            "Illuminate\\Support\\Facades\\Route::get->name",
            "$routes->scope",
            "$router->post"
        ]
    );
    let Value::Chain(get) = &script.body[0] else {
        panic!()
    };
    assert_eq!(get.links[0].line, 6);
    let target = &get.links[0].args[1].value;
    assert_eq!(
        target.items()[0].value,
        Value::Class("App\\Http\\Orders".to_owned())
    );
    assert_eq!(target.items()[1].value.text(), Some("show"));
    let Value::Chain(scope) = &script.body[1] else {
        panic!()
    };
    let inner = scope.links[0].args[1].value.closure().expect("a closure");
    assert_eq!(
        inner.iter().map(line).collect::<Vec<_>>(),
        ["$routes->connect", "require"]
    );
    let Value::Chain(require) = &inner[1] else {
        panic!()
    };
    assert_eq!(
        require.links[0].args[0].value,
        Value::Path(Root::Dir(0), "/more.php".to_owned())
    );
}

#[test]
fn a_text_has_a_hole_for_each_part_that_is_not_fixed() {
    let script = script(
        "<?php\nclass P {\n    const A = 'admin';\n    protected $namespace = 'App\\\\Http';\n    function boot() {\n        f(self::A . '/x', $this->namespace . '\\Api', $y . '/z', \"a/{$b}/c\", $q . $r, base_path('routes/w.php'), config('x'));\n    }\n}\n",
    );
    let (name, body) = &script.methods[0];
    assert_eq!(name, "boot");
    let Value::Chain(call) = &body[0] else {
        panic!()
    };
    let args: Vec<String> = call.links[0].args.iter().map(|a| a.value.open()).collect();
    assert_eq!(
        args[..5],
        ["admin/x", "App\\Http\\Api", "…/z", "a/…/c", "…"]
    );
    assert_eq!(
        call.links[0].args[5].value,
        Value::Path(Root::App, "routes/w.php".to_owned())
    );
}

/// A long chain and a deep nest: no recursion over the chain, and a value
/// that fits the reply of the parse child.
#[test]
fn a_long_chain_and_a_deep_nest_have_limits() {
    let long = format!("<?php\n$r{};\n", "->a('b')".repeat(5_000));
    let Value::Chain(chain) = &script(&long).body[0] else {
        panic!()
    };
    assert_eq!(chain.links.len(), 5_000);
    let deep = format!(
        "<?php\n{}{}\n",
        "$r->g(function () { ".repeat(60),
        "});".repeat(60)
    );
    let found = script(&deep);
    assert!(found.partial);
    let json = serde_json::to_string(&vec![Some(found.clone())]).expect("json");
    let back: Vec<Option<Script>> = serde_json::from_str(&json).expect("the reply is read");
    assert_eq!(back[0].as_ref(), Some(&found));
}

#[test]
fn the_members_of_a_class() {
    let file = code(
        "<?php\nnamespace App;\nuse Symfony\\Component\\Routing\\Attribute\\Route;\n\n#[Route('/admin')]\nabstract class C extends B\n{\n    const N = 'x:y';\n    protected $signature = 'orders:close {id}';\n    #[Route(path: '/a', methods: ['GET'])]\n    public function show() { $o = new class { public function no() {} }; }\n    protected function hidden() {}\n    function open() {}\n}\n",
    );
    let decl = &file.decls[0];
    assert!(decl.is_abstract);
    let methods: Vec<(&str, u32, bool)> = decl
        .methods
        .iter()
        .map(|m| (m.name.as_str(), m.line, m.public))
        .collect();
    assert_eq!(
        methods,
        [
            ("show", 11, true),
            ("hidden", 12, false),
            ("open", 13, true)
        ]
    );
    let routes: Vec<(Option<&str>, u32)> = decl
        .attributes
        .iter()
        .map(|a| (a.method.as_deref(), a.line))
        .collect();
    assert_eq!(routes, [(None, 5), (Some("show"), 10)]);
    assert_eq!(decl.attributes[1].args[0].name.as_deref(), Some("path"));
    assert_eq!(
        decl.texts,
        [("$signature".to_owned(), "orders:close {id}".to_owned())]
    );
}

#[test]
fn the_calls_that_name_a_view() {
    let file = code(
        "<?php\nclass C {\n    function a() {\n        view('orders.show');\n        return View::make($x ? 'a' : 'b');\n        view($name);\n        $mail->markdown('mail.paid')->text($t);\n        new Content(markdown: 'mail.sent');\n        $this->render($t);\n        Inertia::render('Orders/Show', ['a' => 1]);\n        $commands->add('shop close', CloseCommand::class);\n    }\n}\n",
    );
    let views: Vec<String> = file
        .views
        .iter()
        .map(|v| format!("{} {} {}", v.line, v.call, v.names.join("|")))
        .collect();
    assert_eq!(
        views,
        [
            "4 view() orders.show",
            "5 view() a|b",
            "6 view() …",
            "7 ->markdown mail.paid",
            "8 view() mail.sent",
            "9 $this->render …",
            "10 Inertia::render Orders/Show"
        ]
    );
    assert_eq!(
        file.added,
        [("shop close".to_owned(), "CloseCommand".to_owned())]
    );
}
