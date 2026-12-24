use super::super::tests::read;
use super::ReadFrom;

/// The paths of a file: `start path`, with `…` for an open end.
fn paths(source: &str) -> Vec<String> {
    let file = read(source);
    let mut found: Vec<String> = file
        .reads
        .iter()
        .map(|read| {
            let from = match &read.from {
                ReadFrom::File => "file",
                ReadFrom::App => "app",
                ReadFrom::Flask => "flask",
                ReadFrom::Package(name) | ReadFrom::Named(name) => name,
                ReadFrom::Plain => "plain",
            };
            let end = if read.open { "…" } else { "" };
            format!("{from} {}{end}", read.path)
        })
        .collect();
    found.extend(file.read_dynamic.map(|line| format!("? {line}")));
    found
}

const IMPORTS: &str = "import os, glob, joblib, torch\nimport pandas as pd\nfrom pathlib import Path\nfrom importlib.resources import files\nfrom django.conf import settings\nfrom shop.config import DATA\nHERE = Path(__file__).resolve().parent\nROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))\n";

#[test]
fn each_form_of_a_read() {
    for (code, path) in [
        ("open('data/a.csv')", "plain data/a.csv"),
        ("open('data/a.csv', 'rb')", "plain data/a.csv"),
        ("open('out.csv', 'w')", ""),
        ("open('out.csv', mode=m)", ""),
        ("open(HERE / 'a.md', encoding='utf8')", "file a.md"),
        (
            "(HERE / 'prompts' / f'{name}.md').read_text()",
            "file prompts/…",
        ),
        ("HERE.joinpath('a', 'b').iterdir()", "file a/b"),
        ("Path(__file__).parents[1].glob('*.md')", "file /.."),
        ("open(os.path.join(ROOT, 'data', x))", "file /../data/…"),
        ("glob.glob(f'{ROOT}/data/*.json')", "file /../data"),
        ("os.listdir(settings.BASE_DIR / 'content')", "app content"),
        ("pd.read_csv(DATA / 'x.csv')", "shop.config.DATA x.csv"),
        (
            "files('shop.data').joinpath('x.txt').read_text()",
            "shop.data x.txt",
        ),
        ("joblib.load('models/m.joblib')", "plain models/m.joblib"),
        ("open(os.path.join(current_app.root_path, 'x'))", "flask x"),
        ("open(os.getenv('X', 'conf/x.toml'))", "plain conf/x.toml"),
        ("M.from_pretrained('./model')", "plain ./model"),
        ("M.from_pretrained('org/model')", ""),
        ("load_dataset('csv', data_files='d/x.csv')", "plain d/x.csv"),
        ("open('/etc/hosts')", ""),
        ("pd.read_csv('https://a.dev/x.csv')", ""),
        ("zip.open('a')", ""),
        ("(HERE / 'a').write_text(x)", ""),
        ("open(path)", "? 9"),
        ("open(__file__)", "? 9"),
    ] {
        assert_eq!(
            paths(&format!("{IMPORTS}{code}\n")).concat(),
            path,
            "{code}"
        );
    }
}

#[test]
fn a_path_goes_through_names() {
    let code = "class Store:\n    DIR = HERE / 'store'\n    def __init__(self, folder='plans'):\n        self.folder = Path(folder)\n    def a(self):\n        (self.DIR / 'x').read_text()\n        (self.folder / 'y').read_text()\n        a = 'one'\n        a = 'two'\n        open(a)\n";
    assert_eq!(
        paths(&format!("{IMPORTS}{code}")),
        ["file store/x", "plain plans/y", "? 18"]
    );
}
