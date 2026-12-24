use super::{Kind, Views};
use crate::apps::{App, Source};
use crate::child::PhpFiles;

/// The labels of the pages of one file, and the line of its entry.
fn pages(kind: Kind, path: &str, code: &str, views: &[&str]) -> (Vec<String>, Option<u32>) {
    let mut repo: Vec<String> = views.iter().map(|view| (*view).to_owned()).collect();
    repo.push(path.to_owned());
    repo.sort();
    let app = App {
        folder: ".".to_owned(),
        source: Source::Plain,
        manifest: None,
        web: None,
        index: None,
    };
    let mut files = PhpFiles::in_memory(&[(path, code)]);
    files.read_all([&path.to_owned()]).expect("the file");
    let views = Views {
        repo: &repo,
        app: &app,
        kind,
    };
    let (pages, open) = views.of_file(path, files.code(path).expect("the code"));
    let labels = pages.into_iter().map(|shown| shown.page.label).collect();
    (labels, open.and_then(|entry| entry.place?.line))
}

#[test]
fn the_views_of_laravel_and_the_pages_of_inertia() {
    let code = "<?php\nnamespace App;\nclass OrderController {\n function a() { return view('orders.show'); }\n function b() { return view('pkg::x'); }\n function c() { return view('gone'); }\n function d() { return Inertia::render('Orders/Show'); }\n function e() { return $this->render('orders.other'); }\n function f() { return view($name); }\n function g() { return $mail->markdown('mail.paid'); }\n}\n";
    let views = [
        "resources/views/orders/show.blade.php",
        "resources/views/orders/other.blade.php",
        "resources/views/mail/paid.php",
        "resources/js/pages/Orders/Show.tsx",
    ];
    assert_eq!(
        pages(Kind::Laravel, "app/OrderController.php", code, &views),
        (
            ["orders/show.blade.php", "Orders/Show.tsx", "mail/paid.php"]
                .map(str::to_owned)
                .to_vec(),
            Some(9)
        )
    );
}

#[test]
fn the_templates_of_symfony() {
    let code = "<?php\nnamespace App;\nuse Symfony\\Bridge\\Twig\\Attribute\\Template;\nclass OrderController {\n #[Template('order/list.html.twig')]\n function a() {}\n function b() { return $this->render($x ? 'order/a.html.twig' : 'order/b.html.twig'); }\n function c() { return $this->render('@Shop/x.html.twig'); }\n function d() { $twig->render($name); }\n}\n";
    let views = [
        "templates/order/a.html.twig",
        "templates/order/b.html.twig",
        "templates/order/list.html.twig",
    ];
    let (labels, open) = pages(Kind::Symfony, "src/OrderController.php", code, &views);
    assert_eq!(
        labels,
        [
            "order/a.html.twig",
            "order/b.html.twig",
            "order/list.html.twig"
        ]
    );
    assert_eq!(open, None);
}

#[test]
fn the_templates_of_cakephp() {
    let code = "<?php\nnamespace App\\Controller\\Admin;\nclass OrdersController extends AppController {\n public function viewAll() {}\n public function add() { $this->viewBuilder()->setTemplate('form'); }\n public function b() { $this->render('/Pages/home'); }\n public function c() { $this->render($x); }\n}\n";
    let views = [
        "templates/Admin/Orders/view_all.php",
        "templates/Admin/Orders/form.php",
        "templates/Pages/home.php",
        "src/Template/Admin/Orders/add.ctp",
    ];
    assert_eq!(
        pages(
            Kind::Cake,
            "src/Controller/Admin/OrdersController.php",
            code,
            &views
        ),
        (
            [
                "Admin/Orders/form.php",
                "Pages/home.php",
                "Admin/Orders/view_all.php",
                "Admin/Orders/add.ctp"
            ]
            .map(str::to_owned)
            .to_vec(),
            Some(7)
        )
    );
    let mailer = "<?php\nnamespace App\\Mailer;\nclass M extends Mailer { function a() { $this->viewBuilder()->setTemplate('paid'); } }\n";
    let views = [
        "templates/email/html/paid.php",
        "templates/email/text/paid.php",
    ];
    let (labels, _) = pages(Kind::Cake, "src/Mailer/M.php", mailer, &views);
    assert_eq!(labels, ["email/html/paid.php", "email/text/paid.php"]);
}
