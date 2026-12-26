use super::draw;
use crate::apps::{App, Source};
use crate::child::PhpFiles;
use crate::routes::{Drawn, Target};

fn app(files: &[(&str, &str)]) -> Drawn {
    let mut repo: Vec<String> = files.iter().map(|(path, _)| (*path).to_owned()).collect();
    repo.sort();
    let kept: Vec<&str> = files
        .iter()
        .map(|(path, _)| *path)
        .filter(|path| path.starts_with("src/"))
        .collect();
    let app = App {
        folder: ".".to_owned(),
        source: Source::Symfony,
        manifest: Some("composer.json".to_owned()),
        web: None,
        index: None,
    };
    let mut memory = PhpFiles::in_memory(files);
    let paths: Vec<String> = kept.iter().map(|path| (*path).to_owned()).collect();
    memory.read_all(&paths).expect("the files");
    draw(&repo, &app, &kept, &mut memory).expect("the routes")
}

fn lines(drawn: &Drawn) -> Vec<String> {
    drawn
        .routes
        .iter()
        .map(|route| {
            let target = match &route.target {
                Target::Class(class, Some(method)) => format!("{class}::{method}"),
                Target::Class(class, None) => class.clone(),
                Target::App | Target::Component(_) => "-".to_owned(),
                Target::Unknown => "?".to_owned(),
            };
            format!("{} {} {target}", route.method, route.path)
        })
        .collect()
}

fn entries(drawn: &Drawn) -> Vec<(&str, String)> {
    drawn
        .entries
        .iter()
        .map(|entry| {
            let place = entry.place.as_ref().map_or(String::new(), |place| {
                format!("{}:{}", place.path, place.line.unwrap_or(0))
            });
            (entry.text.as_str(), place)
        })
        .collect()
}

const USE: &str = "<?php\nnamespace App\\Controller;\nuse Symfony\\Component\\Routing\\Attribute\\Route;\nuse Symfony\\Component\\HttpFoundation\\Request;\n";

#[test]
fn the_attributes_of_a_controller() {
    let orders = format!(
        "{USE}#[Route('/orders', name: 'order_', methods: ['GET'])]\nfinal class OrderController {{\n#[Route('/', name: 'index')]\npublic function index() {{}}\n#[Route(path: '/{{id<\\d+>}}/{{page?1}}', methods: [Request::METHOD_POST])]\n#[Route('/old/{{id:order}}')]\npublic function show() {{}}\n#[Route(['en' => '/new', 'fr' => '/neuf'])]\nfunction add() {{}}\n}}\n"
    );
    let one = format!(
        "{USE}#[Route('/hook', methods: 'POST')]\nclass Hook {{ public function __invoke() {{}} }}\n"
    );
    let not = "<?php\nnamespace App\\Controller;\nuse Other\\Route;\n#[Route('/no')]\nclass Not { function __invoke() {} }\n";
    let old = "<?php\nnamespace App\\Controller;\nuse Symfony\\Component\\Routing\\Annotation\\Route;\n/** @Route(\"/old\") */\nclass Old {\n/** @Route(\"/x\", methods={\"GET\"}) */\nfunction a() {}\n/** @Route(\"/gone\") */\n\n/** Another. */\nfunction b() {} }\n";
    let drawn = app(&[
        ("src/Controller/Hook.php", &one),
        ("src/Controller/Not.php", not),
        ("src/Controller/Old.php", old),
        ("src/Controller/OrderController.php", &orders),
    ]);
    assert_eq!(
        lines(&drawn),
        [
            "POST /hook App\\Controller\\Hook",
            "GET /old/x App\\Controller\\Old::a",
            "GET /orders/ App\\Controller\\OrderController::index",
            "GET /orders/{id}/{page?} App\\Controller\\OrderController::show",
            "POST /orders/{id}/{page?} App\\Controller\\OrderController::show",
            "GET /orders/old/{id} App\\Controller\\OrderController::show",
            "GET /orders/new App\\Controller\\OrderController::add",
            "GET /orders/neuf App\\Controller\\OrderController::add",
        ]
    );
    assert!(drawn.entries.is_empty());
}

fn class(space: &str, path: &str) -> String {
    format!(
        "<?php\nnamespace {space};\nuse Symfony\\Component\\Routing\\Attribute\\Route;\nclass C {{ #[Route('{path}')] function a() {{}} }}\n"
    )
}

#[test]
fn the_yaml_files_give_routes_and_prefixes() {
    let main = "about:\n    path: /about\n    template: page/about.html.twig\nfeed:\n    path: { en: /feed, fr: /flux }\n    controller: App\\Feed::show\n    methods: [GET, HEAD]\nold:\n    path: /old\n    controller: Symfony\\Bundle\\FrameworkBundle\\Controller\\RedirectController::urlRedirectAction\nsite:\n    resource:\n        path: ../src/Controller/\n        namespace: App\\Controller\n    type: attribute\n    prefix: /{_locale}\nmore:\n    resource: 'more/list.yaml'\n    prefix: /more\nwhen@dev:\n    _errors:\n        resource: '@FrameworkBundle/Resources/config/routing/errors.php'\n";
    let list = "one:\n    path: /one/{id}\n    defaults: { _controller: 'App\\One' }\n";
    let drawn = app(&[
        ("config/more/list.yaml", list),
        ("config/routes.yaml", main),
        ("config/routes/bad.yaml", "a: &x\n  b: c\n"),
        ("src/Admin/C.php", &class("App\\Admin", "/a")),
        ("src/Controller/C.php", &class("App\\Controller", "/b")),
    ]);
    assert_eq!(
        lines(&drawn),
        [
            "ANY /about -",
            "GET /feed App\\Feed::show",
            "HEAD /feed App\\Feed::show",
            "GET /flux App\\Feed::show",
            "HEAD /flux App\\Feed::show",
            "ANY /more/one/{id} App\\One",
            "ANY /…/a App\\Admin\\C::a",
            "ANY /{_locale}/b App\\Controller\\C::a",
        ]
    );
    assert_eq!(
        entries(&drawn),
        [
            (
                "route files that cannot be read",
                "config/routes/bad.yaml:0".to_owned()
            ),
            (
                "routes whose path is not a fixed text",
                "src/Admin/C.php:4".to_owned()
            ),
        ]
    );
}

#[test]
fn the_php_files_give_routes_and_prefixes() {
    let main = "<?php\nuse App\\Blog;\nreturn static function (RoutingConfigurator $routes): void {\n    $routes->import('../src/Controller/', 'attribute')->prefix('/api');\n    $routes->add('list', '/blog')->controller([Blog::class, 'list'])->methods(['GET'])\n        ->add('show', '/blog/{slug}')->controller(Blog::class);\n    $routes->collection('x_')->prefix('/x')->add('y', '/y')->controller('App\\Blog::y');\n};\n";
    let other = "<?php\nuse App\\Shop;\nreturn Routes::config([\n    'cart' => [\n        'path' => '/cart',\n        'controller' => [Shop::class, 'cart'],\n        'methods' => ['POST'],\n    ],\n]);\n";
    let drawn = app(&[
        ("config/routes.php", main),
        ("config/routes/shop.php", other),
        ("src/Controller/C.php", &class("App\\Controller", "/b")),
    ]);
    assert_eq!(
        lines(&drawn),
        [
            "GET /blog App\\Blog::list",
            "ANY /blog/{slug} App\\Blog",
            "ANY /x/y App\\Blog::y",
            "POST /cart App\\Shop::cart",
            "ANY /api/b App\\Controller\\C::a",
        ]
    );
    assert_eq!(drawn.routes[3].place.line, Some(4));
    assert!(drawn.entries.is_empty());
}
