//! The apps of the tests of the kept descriptions, one for each manifest.

/// One app of the tests: its files, the file that breaks, and the parts with
/// a text.
pub struct Case {
    pub files: &'static [(&'static str, &'static str)],
    pub manifest: &'static str,
    pub parts: &'static [&'static str],
}

pub const JS: Case = Case {
    files: &[
        (
            "web/package.json",
            "{\"name\":\"web\",\"dependencies\":{\"express\":\"4\"}}\n",
        ),
        (
            "web/src/index.js",
            "const app = require(\"express\")();\napp.listen(3000);\n",
        ),
    ],
    manifest: "web/package.json",
    parts: &["web/package.json", "web/src/index.js"],
};

pub const VERCEL: Case = Case {
    files: &[
        (
            "web/package.json",
            "{\"name\":\"web\",\"dependencies\":{\"express\":\"4\"}}\n",
        ),
        (
            "web/src/index.js",
            "const app = require(\"express\")();\napp.listen(3000);\n",
        ),
        (
            "web/vercel.json",
            "{\"crons\":[{\"path\":\"/api/clean\",\"schedule\":\"0 5 * * *\"}]}\n",
        ),
    ],
    manifest: "web/vercel.json",
    parts: &["vercel-cron:/api/clean", "web/src/index.js"],
};

pub const PHP: Case = Case {
    files: &[
        (
            "shop/composer.json",
            "{\"name\":\"tests/shop\",\"autoload\":{\"psr-4\":{\"Shop\\\\\":\"src/\"}}}\n",
        ),
        (
            "shop/src/Order.php",
            "<?php\nnamespace Shop;\nclass Order {}\n",
        ),
    ],
    manifest: "shop/composer.json",
    parts: &["shop/composer.json", "shop/src/Order.php"],
};

pub const PYTHON: Case = Case {
    files: &[
        (
            "api/pyproject.toml",
            "[project]\nname = \"api\"\nversion = \"1\"\n",
        ),
        ("api/api/__init__.py", ""),
        ("api/api/orders.py", "def orders():\n    return []\n"),
    ],
    manifest: "api/pyproject.toml",
    parts: &["api/pyproject.toml", "api/api/orders.py"],
};

pub const RUBY: Case = Case {
    files: &[
        (
            "pay/pay.gemspec",
            "Gem::Specification.new do |s|\n  s.name = \"pay\"\n  s.files = [\"lib/pay.rb\"]\nend\n",
        ),
        ("pay/lib/pay.rb", "module Pay\n  def self.pay\n  end\nend\n"),
    ],
    manifest: "pay/pay.gemspec",
    parts: &["pay/pay.gemspec", "pay/lib/pay.rb"],
};

pub const RUST: Case = Case {
    files: &[
        ("src/lib.rs", "pub mod orders;\npub fn start() {}\n"),
        ("src/orders.rs", "pub fn orders() {}\n"),
    ],
    manifest: "src/lib.rs",
    parts: &["src/orders.rs"],
};

pub const SHOP: &str = "[package]\nname = \"shop\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";

/// A member of a workspace.
pub const MEMBER: Case = Case {
    files: &[
        (
            "Cargo.toml",
            "[workspace]\nmembers = [\"crates/*\"]\nresolver = \"2\"\n",
        ),
        ("crates/shop/Cargo.toml", SHOP),
        (
            "crates/shop/src/lib.rs",
            "pub mod orders;\npub fn start() {}\n",
        ),
        ("crates/shop/src/orders.rs", "pub fn orders() {}\n"),
        (
            "crates/pay/Cargo.toml",
            "[package]\nname = \"pay\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        ),
        ("crates/pay/src/lib.rs", "pub fn pay() {}\n"),
    ],
    manifest: "crates/shop/Cargo.toml",
    parts: &[
        "crates/shop/src/lib.rs",
        "crates/shop/src/orders.rs",
        "crates/pay/src/lib.rs",
    ],
};

pub const GO: Case = Case {
    files: &[
        ("tools/go.mod", "module example.com/tools\n\ngo 1.21\n"),
        ("tools/main.go", "package main\n\nfunc main() {}\n"),
        ("tools/sync/sync.go", "package sync\n\nfunc Run() {}\n"),
    ],
    manifest: "tools/go.mod",
    parts: &["tools/go.mod", "tools/sync/sync.go"],
};

pub const WRANGLER: Case = Case {
    files: &[(
        "worker/wrangler.toml",
        "name = \"shop\"\n[[d1_databases]]\nbinding = \"DB\"\ndatabase_name = \"shop\"\n[triggers]\ncrons = [\"0 5 * * *\"]\n",
    )],
    manifest: "worker/wrangler.toml",
    parts: &["cron-trigger:shop"],
};
