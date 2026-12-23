use super::{added, name, of_class};
use crate::parse::PhpParser;
use crate::views::Kind;

/// The names of the commands of the first class; `…` for one that the text
/// of the code does not give.
fn names(kind: Kind, path: &str, code: &str, inherited: bool) -> Vec<String> {
    let code = format!("<?php\nnamespace App;\n{code}\n");
    let file = PhpParser::new().expect("parser").code(&code);
    let list = added(std::iter::once(&file));
    of_class(kind, path, &file.decls[0], &list, |_| inherited)
        .into_iter()
        .map(|command| {
            let name = command.name.unwrap_or_else(|| "…".to_owned());
            command
                .method
                .map_or(name.clone(), |method| format!("{name} {method}"))
        })
        .collect()
}

#[test]
fn the_name_is_the_first_word_and_the_first_of_its_names() {
    assert_eq!(
        name("orders:close\n   {id}").as_deref(),
        Some("orders:close")
    );
    assert_eq!(name("|app:hidden|app:x").as_deref(), Some("app:hidden"));
    assert_eq!(name("a:… {id}"), None);
    assert_eq!(name("a:b {--x=…}").as_deref(), Some("a:b"));
    assert_eq!(name(""), None);
}

#[test]
fn the_commands_of_laravel_and_symfony() {
    let path = "app/Console/Commands/X.php";
    let laravel = |code: &str| names(Kind::Laravel, path, code, false);
    assert_eq!(
        laravel("class X extends Command { protected $signature = 'a:b {id}'; }"),
        ["a:b"]
    );
    assert_eq!(
        laravel(
            "use Illuminate\\Console\\Attributes\\Signature;\n#[Signature('c:d {id}')]\nclass X extends Command {}"
        ),
        ["c:d"]
    );
    assert!(laravel("abstract class X extends Command { protected $signature = 'a'; }").is_empty());
    assert!(
        names(
            Kind::Laravel,
            "app/Doc.php",
            "class Doc extends Model { public $signature = 'a'; }",
            false
        )
        .is_empty()
    );
    let symfony = |code: &str| names(Kind::Symfony, "src/X.php", code, false);
    let uses = "use Symfony\\Component\\Console\\Attribute\\AsCommand;\n";
    assert_eq!(
        symfony(&format!(
            "{uses}#[AsCommand(name: self::NAME)]\nclass X extends Command {{ const NAME = 'app:x'; }}"
        )),
        ["app:x"]
    );
    assert_eq!(
        symfony(&format!(
            "{uses}class X {{ #[AsCommand('a:one')] function one() {{}} #[AsCommand(Y::Z)] function two() {{}} }}"
        )),
        ["a:one one", "… two"]
    );
    assert_eq!(
        symfony(
            "class X extends ContainerAwareCommand { function configure() { $this->setName('old:x')->setDescription('x'); } }"
        ),
        ["old:x"]
    );
    assert_eq!(
        symfony("class X extends Command { static $defaultName = 'y'; }"),
        ["y"]
    );
}

#[test]
fn the_commands_of_cakephp() {
    let path = "src/Command/CloseOrdersCommand.php";
    let class = "class CloseOrdersCommand extends Command";
    let cake = |body: &str, inherited| {
        names(
            Kind::Cake,
            path,
            &format!("{class} {{ {body} }}"),
            inherited,
        )
    };
    assert_eq!(cake("", false), ["close_orders"]);
    assert_eq!(cake("", true), ["…"]);
    assert_eq!(
        cake(
            "static function defaultName(): string { return 'shop close'; }",
            false
        ),
        ["shop close"]
    );
    assert_eq!(
        cake(
            "static function defaultName(): string { return 'x ' . parent::defaultName(); }",
            false
        ),
        ["…"]
    );
    assert_eq!(
        cake(
            "function x($c) { $c->add('shop end', CloseOrdersCommand::class); }",
            false
        ),
        ["shop end"]
    );
}
