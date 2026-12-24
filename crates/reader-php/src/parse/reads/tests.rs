use super::ReadFrom;
use crate::parse::PhpParser;

/// Each read as `<line> <start>:<path>`, with `…` for an open one.
fn reads(code: &str) -> (Vec<String>, Option<u32>) {
    let file = PhpParser::new()
        .expect("parser")
        .code(&format!("<?php\n{code}\n"));
    let list = file
        .reads
        .iter()
        .map(|read| {
            let from = match read.from {
                ReadFrom::App => "app".to_owned(),
                ReadFrom::File(up) => format!("file{up}"),
                ReadFrom::Cake => "cake".to_owned(),
                ReadFrom::Plain => "plain".to_owned(),
            };
            let open = if read.open { "…" } else { "" };
            format!("{} {from}:{}{open}", read.line, read.path)
        })
        .collect();
    (list, file.read_dynamic)
}

#[test]
fn the_calls_and_the_starts_of_laravel() {
    let (found, open) = reads(
        "file_get_contents(base_path('content/a.md'));
File::allFiles(resource_path('docs'));
file_get_contents(base_path(\"content/{$slug}.md\"));
glob(resource_path('data') . '/*.json');
File::get(database_path().'/data/'.$name.'.json');
fopen(base_path('x.csv'), 'w');
file_get_contents('php://input');
file_get_contents('https://a.dev/x');
file_get_contents($path);
$request->file('photo');
scandir('content');
",
    );
    assert_eq!(
        found,
        [
            "2 app:/content/a.md",
            "3 app:resources/docs",
            "4 app:/content…",
            "5 app:resources/data",
            "6 app:database/data…",
            "12 plain:content",
        ]
    );
    assert_eq!(open, Some(10));
}

#[test]
fn the_starts_of_symfony_and_cakephp() {
    let (found, open) = reads(
        "class C {
    const DOCS = __DIR__ . '/../docs';
    function __construct(#[Autowire('%kernel.project_dir%/content')] private string $dir, #[Autowire(param: 'kernel.project_dir')] private string $root) {}
    function a() { return (new Finder())->files()->in($this->dir)->name('*.md'); }
    function b() { return Yaml::parseFile($this->root . '/data/list.yaml'); }
    function c() { return file(self::DOCS . '/index.md'); }
    function d() { $p = $this->getParameter('kernel.project_dir') . '/content'; return new \\DirectoryIterator(\"$p/news\"); }
    function e() { return file_get_contents(ROOT . DS . 'content' . DS . $x . '.md'); }
    function f() { return parse_ini_file(CONFIG . 'towns.ini'); }
    function g() { return readfile(dirname(__DIR__, 2) . '/a.txt'); }
    function h() { $query->in($list); }
}",
    );
    assert_eq!(
        found,
        [
            "5 app:/content",
            "6 app:/data/list.yaml",
            "7 file0:/../docs/index.md",
            "8 app:/content/news",
            "9 cake:/content…",
            "10 cake:config/towns.ini",
            "11 file2:/a.txt",
        ]
    );
    assert_eq!(open, None);
}
