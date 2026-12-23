use super::{Named, PhpFile, PhpParser, Start};

fn parse(source: &str) -> PhpFile {
    PhpParser::new().expect("a parser").code(source)
}

/// The class names of a file: `name:line`, with `u` for a `use` and `+` for
/// a name in the code.
fn classes(source: &str) -> Vec<String> {
    parse(source)
        .classes
        .iter()
        .map(|class| {
            let marks = [(class.imported, "u"), (class.used, "+")];
            let marks: String = marks.iter().filter(|m| m.0).map(|m| m.1).collect();
            format!("{}:{}{marks}", class.name, class.line)
        })
        .collect()
}

#[test]
fn each_place_that_names_a_class_counts() {
    let source = "<?php
namespace App;
#[Attr(One::class)]
class C extends Base implements I1, namespace\\I2 {
  use T1, T2;
  public ?Prop $p = null;
  public function m(P1|P2 $b, self $s): ?Ret {
    try { new Made; $k = $b instanceof Inst; Stat::go(); Prp::$x; Kon::Y; }
    catch (E1 | \\E2 $e) { return fn (Arg $q): Rr => static::z() . parent::m(); }
    new class extends Anon {};
  }
}
";
    let mut found = classes(source);
    found.sort();
    assert_eq!(
        found,
        [
            "App\\Anon:10+",
            "App\\Arg:9+",
            "App\\Attr:3+",
            "App\\Base:4",
            "App\\E1:9+",
            "App\\I1:4+",
            "App\\I2:4+",
            "App\\Inst:8+",
            "App\\Kon:8+",
            "App\\Made:8+",
            "App\\One:3+",
            "App\\P1:7+",
            "App\\P2:7+",
            "App\\Prop:6+",
            "App\\Prp:8+",
            "App\\Ret:7+",
            "App\\Rr:9+",
            "App\\Stat:8+",
            "App\\T1:5+",
            "App\\T2:5+",
            "E2:9+",
        ]
    );
}

#[test]
fn a_use_gives_the_full_name_and_its_line() {
    let source = "<?php
namespace App\\Http;
use App\\Models\\Order;
use App\\Models\\{Customer, Line as Row, function total, const MAX};
use \\Lib\\Tax as T, Lib\\Rate;
use function App\\fmt;
$x = [new Order, Row::class, T::of(), T\\Low::of(), MAX, 'App\\Models\\Gone'];
/** @var Hidden $y */
";
    assert_eq!(
        classes(source),
        [
            "App\\Models\\Order:3u+",
            "App\\Models\\Customer:4u",
            "App\\Models\\Line:4u+",
            "Lib\\Tax:5u+",
            "Lib\\Rate:5u",
            "Lib\\Tax\\Low:7+",
        ]
    );
}

#[test]
fn the_declarations_with_their_full_names_and_parents() {
    let source = "<?php
namespace A { interface I extends J, \\K {} }
namespace B { final class C extends I {} trait T {} enum E: string { case X = 'x'; } }
";
    let file = parse(source);
    let found: Vec<(&str, u32, Vec<&str>)> = file
        .decls
        .iter()
        .map(|decl| {
            let extends = decl.extends.iter().map(String::as_str).collect();
            (decl.name.as_str(), decl.line, extends)
        })
        .collect();
    assert_eq!(
        found,
        [
            ("A\\I", 2, vec!["A\\J", "K"]),
            ("B\\C", 3, vec!["B\\I"]),
            ("B\\T", 3, vec![]),
            ("B\\E", 3, vec![]),
        ]
    );
}

#[test]
fn the_functions_and_their_calls() {
    let source = "<?php
namespace App;
use function Lib\\price;
if (!function_exists('fmt')) { function fmt($a) { function inner() {} return price($a); } }
class A { function b() { fmt(1); \\strlen('x'); $this->fmt(2); A::fmt(); } }
";
    let file = parse(source);
    assert_eq!(file.functions, ["app\\fmt"]);
    let calls: Vec<(Vec<String>, u32)> = file
        .calls
        .iter()
        .map(|call| (call.names.clone(), call.line))
        .collect();
    let names = |list: &[&str]| list.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>();
    assert_eq!(
        calls,
        [
            (names(&["app\\function_exists", "function_exists"]), 4),
            (names(&["lib\\price"]), 4),
            (names(&["app\\fmt", "fmt"]), 5),
            (names(&["strlen"]), 5),
        ]
    );
}

#[test]
fn the_paths_of_a_require() {
    let source = "<?php
define('ROOT', dirname(__DIR__));
const LIB = __DIR__ . '/lib';
require __DIR__ . '/a.php';
require_once(dirname(__FILE__) . '/b.php');
include dirname(__DIR__, 2) . DIRECTORY_SEPARATOR . 'c.php';
include_once 'd.php';
require ROOT . '/e.php';
require LIB . \"/f.php\";
$app = require __DIR__.'/g.php';
";
    let file = parse(source);
    let found: Vec<(Start, &str, u32)> = file
        .requires
        .iter()
        .map(|r| (r.start, r.path.as_str(), r.line))
        .collect();
    assert_eq!(
        found,
        [
            (Start::Dir(0), "/a.php", 4),
            (Start::Dir(0), "/b.php", 5),
            (Start::Dir(2), "/c.php", 6),
            (Start::Plain, "d.php", 7),
            (Start::Dir(1), "/e.php", 8),
            (Start::Dir(0), "/lib/f.php", 9),
            (Start::Dir(0), "/g.php", 10),
        ]
    );
    assert_eq!(file.dynamic, None);
    let source = "<?php\nrequire $x;\nrequire \"lib/{$y}.php\";\nrequire OTHER . '/x.php';\n";
    let file = parse(source);
    assert!(file.requires.is_empty());
    assert_eq!(file.dynamic, Some(2));
}

fn doc(source: &str) -> Option<String> {
    let file = parse(source);
    match file.decls.first() {
        Some(decl) => decl.doc.as_ref().map(|doc| doc.text.clone()),
        None => file.doc.map(|doc| doc.text),
    }
}

#[test]
fn the_block_of_a_class_also_with_attributes_between() {
    for source in [
        "<?php\n/** One order. */\nclass Order {}\n",
        "<?php\n/** One order. */\n\n#[Table('orders')]\n#[Audit]\nfinal readonly class Order {}\n",
        "<?php\n#[Table('orders')]\n/** One order. */\nclass Order {}\n",
        "<?php\n/** One order. */\n// phpcs:ignore\nclass Order {}\n",
        "<?php\n/** Old. */\n/** One order. */\nabstract class Order {}\n",
    ] {
        assert_eq!(doc(source).as_deref(), Some("One order."), "{source}");
    }
    for source in [
        "<?php\n// One order.\nclass Order {}\n",
        "<?php\n/* One order. */\nclass Order {}\n",
        "<?php\n/** The file. */\nuse A\\B;\nclass Order {}\n",
        "<?php\n/** Class Order */\nclass Order {}\n",
    ] {
        assert_eq!(doc(source), None, "{source}");
    }
}

#[test]
fn the_block_of_a_file_with_no_class() {
    for source in [
        "<?php\n/** Formats a price. */\n\nfunction fmt() {}\n",
        "<?php\ndeclare(strict_types=1);\n\n/** Formats a price. */\n",
        "#!/usr/bin/env php\n<?php\n/** Copyright A. */\n\n/** Formats a price. */\n\nrun();\n",
        "<?php\n/** Formats a price. */\n/** The function. */\nfunction fmt() {}\n",
    ] {
        assert_eq!(doc(source).as_deref(), Some("Formats a price."), "{source}");
    }
    for source in [
        "<?php\n/** The function. */\nfunction fmt() {}\n",
        "<?php\n$a = 1;\n/** Late. */\n\n",
    ] {
        assert_eq!(doc(source), None, "{source}");
    }
}

#[test]
fn the_named_argument_list_is_no_error() {
    let file = parse("<?php\nf(list: $a, b: new Order);\nnew X(user: 1, list: Row::all());\n");
    assert!(!file.partial);
    assert_eq!(file.classes.len(), 3, "{:?}", file.classes);
}

#[test]
fn an_error_in_a_method_hides_only_its_statement() {
    let source = "<?php
class A {
  function b() { $x = ; }
  function c(): Late { return new Later(); }
}
class B {}
";
    let file = parse(source);
    assert!(file.partial);
    assert_eq!(file.decls.len(), 2);
    assert_eq!(classes(source), ["Late:4+", "Later:4+"]);
}

#[test]
fn an_error_at_the_top_hides_the_rest_of_the_file() {
    let source = "<?php\nuse A\\B;\nfunction f( {\nclass C { function d(): E {} }\n";
    let file = parse(source);
    assert!(file.partial);
    assert!(file.decls.is_empty());
    assert_eq!(classes(source), ["A\\B:2u"]);
}

#[test]
fn html_around_the_code_is_no_error() {
    let source = "<h1><?= $title ?></h1>\n<?php foreach ($a as $b): ?>\n<p><?= new Money($b) ?></p>\n<?php endforeach; ?>\n";
    let file = parse(source);
    assert!(!file.partial);
    assert_eq!(classes(source), ["Money:3+"]);
}

#[test]
fn a_file_with_too_many_references_is_over_the_limit() {
    use std::fmt::Write as _;
    let mut source = "<?php\n".to_owned();
    for n in 0..10_010 {
        writeln!(source, "new C{n};").expect("a line");
    }
    let file = parse(&source);
    assert!(file.over);
    assert_eq!(file.classes.len(), super::REFERENCES);
}

#[test]
fn the_words_of_cakephp() {
    let source = "<?php
class A {
  function b($x) {
    $this->fetchTable('Orders'); $this->fetchTable($x);
    TableRegistry::getTableLocator()->get('Shop.Lines');
    \\Cake\\ORM\\TableRegistry::get('Old'); $request->get('page');
    $this->hasMany('Late', ['foreignKey' => 'x', 'className' => 'Loans']);
    $this->hasOne('Typed', ['className' => T::class]);
    $this->loadComponent('Cart'); $this->addBehavior('Timestamp');
    return $this->Orders->find() . $this->name;
  }
}
";
    let found: Vec<(Named, String, String, u32)> = parse(source)
        .conventions
        .into_iter()
        .map(|c| (c.named, c.word, c.written, c.line))
        .collect();
    let row =
        |named, word: &str, written: &str, line| (named, word.to_owned(), written.to_owned(), line);
    assert_eq!(
        found,
        [
            row(Named::Table, "Orders", "fetchTable Orders", 4),
            row(Named::Table, "Shop.Lines", "table Shop.Lines", 5),
            row(Named::Table, "Old", "table Old", 6),
            row(Named::Table, "Loans", "hasMany Late", 7),
            row(Named::Component, "Cart", "loadComponent Cart", 9),
            row(Named::Behavior, "Timestamp", "addBehavior Timestamp", 9),
            row(Named::Property, "Orders", "table Orders", 10),
        ]
    );
}

#[test]
fn the_variables_and_the_engine_of_pdo() {
    let source = "<?php
env('A', 'x'); getenv('B'); Env::get('C'); $_ENV['D']; $_SERVER['E']; env($x); getenv();
class S { function __construct(#[Autowire(env: 'F')] string $f, #[Autowire('G')] $g) {} }
new PDO('mysql:host=a;dbname=b', $u, 'secret'); new \\PDO(\"sqlite:$file\"); new PDO($dsn); new Pdo('pgsql:' . $x);
";
    let file = parse(source);
    let names: Vec<(Option<&str>, u32)> = file
        .env
        .iter()
        .map(|read| (read.name.as_deref(), read.line))
        .collect();
    assert_eq!(
        names,
        [
            (Some("A"), 2),
            (Some("B"), 2),
            (Some("C"), 2),
            (Some("D"), 2),
            (None, 2),
            (Some("F"), 3),
        ]
    );
    let engines: Vec<&str> = file.pdo.iter().map(|(engine, _)| engine.as_str()).collect();
    assert_eq!(engines, ["mysql", "sqlite", "pgsql"]);
}
