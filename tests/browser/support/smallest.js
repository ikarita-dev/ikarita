// The smallest app of each language, each with one source file or almost
// one: a person tries the tool first with such an app. The second commit
// changes the code, so the view Change has something to show.

const fs = require('node:fs');
const path = require('node:path');
const { ScratchRepo } = require('./repo');
const { write } = require('./write');

const cargo = (more = '') => `[package]\nname = "tiny"\nversion = "0.1.0"\nedition = "2021"\n\n[dependencies]\naxum = "0.8"\n${more}`;
const SQLX = 'sqlx = { version = "0.8", features = ["postgres"] }\n';
const HI = 'use axum::{Router, routing::get};\n\nasync fn hi() -> &\'static str { "hi" }\n\n';
const MAIN = 'fn main() {\n    let _app: Router = Router::new().route("/hi", get(hi));\n}\n';
const GO = 'package main\n\nimport "net/http"\n\nfunc main() {\n\thttp.HandleFunc("/hi", hi)\n\thttp.ListenAndServe(":8080", nil)\n}\n\nfunc hi(w http.ResponseWriter, r *http.Request) {}\n';
const GO_MOD = 'module example.com/tiny\n\ngo 1.22\n';

// By name: the files, and the file that the second commit changes. `sees` is
// a text of the first picture of an app whose requests the map follows.
const APPS = {
  'rust-main': { files: { 'Cargo.toml': cargo(), 'src/main.rs': HI + MAIN }, sees: ['request', 'routes', '/hi'] },
  'rust-lib': { files: { 'Cargo.toml': cargo(), 'src/lib.rs': `${HI}pub fn app() -> Router {\n    Router::new().route("/hi", get(hi))\n}\n` }, sees: ['request', 'routes', '/hi'] },
  'rust-lib-and-empty-main': { files: { 'Cargo.toml': cargo(), 'src/lib.rs': `${HI}pub fn app() -> Router {\n    Router::new().route("/hi", get(hi))\n}\n`, 'src/main.rs': 'fn main() {}\n' }, sees: ['request', 'routes', '/hi'] },
  'rust-table': { files: { 'Cargo.toml': cargo(SQLX), 'src/main.rs': `${HI}async fn bikes() {\n    sqlx::query("SELECT id FROM bikes").execute(&pool()).await.unwrap();\n}\n\n${MAIN.replace(';\n}', '.route("/bikes", get(bikes));\n}')}` }, sees: ['request', 'routes', '/hi', '1 table: bikes', 'PostgreSQL'] },
  'rust-page': { files: { 'Cargo.toml': cargo('askama = "0.12"\n'), 'templates/hi.html': '<p>hi</p>\n', 'src/main.rs': `use askama::Template;\n\n#[derive(Template)]\n#[template(path = "hi.html")]\nstruct Hi;\n\n${HI.replace('"hi" }', 'Hi.render().unwrap().leak() }')}${MAIN}` }, sees: ['request', 'routes', 'shows 1 page', 'hi.html'] },
  'rust-workspace': { files: { 'Cargo.toml': '[workspace]\nmembers = ["crates/web"]\n', 'crates/web/Cargo.toml': cargo(), 'crates/web/src/main.rs': HI + MAIN }, sees: ['request', 'routes', '/hi'] },
  'rust-two-files': { files: { 'Cargo.toml': cargo(), 'src/main.rs': 'mod web;\n\nfn main() {\n    let _app = web::app();\n}\n', 'src/web.rs': `${HI}pub fn app() -> Router {\n    Router::new().route("/hi", get(hi))\n}\n` }, sees: ['request', 'routes', 'web.rs', '/hi'] },
  'rust-no-route': { files: { 'Cargo.toml': cargo().replace('axum = "0.8"\n', ''), 'src/main.rs': 'fn main() {}\n' } },
  'go-main': { files: { 'go.mod': GO_MOD, 'main.go': GO }, sees: ['request', '/hi'] },
  'go-cmd': { files: { 'go.mod': GO_MOD, 'cmd/web/main.go': GO }, sees: ['request', '/hi'] },
  'go-no-route': { files: { 'go.mod': GO_MOD, 'main.go': 'package main\n\nfunc main() {}\n' } },
  'js-express': { files: { 'package.json': '{ "name": "tiny", "main": "index.js", "dependencies": { "express": "^4.0.0" } }\n', 'index.js': "const app = require('express')();\n\napp.get('/hi', (request, response) => response.send('hi'));\napp.listen(3000);\n" } },
  'js-next': { files: { 'package.json': '{ "name": "tiny", "dependencies": { "next": "^15.0.0", "react": "^19.0.0" } }\n', 'app/page.tsx': 'export default function Page() {\n  return <p>hi</p>;\n}\n' } },
  'python-flask': { files: { 'requirements.txt': 'flask\n', 'app.py': 'from flask import Flask\n\napp = Flask(__name__)\n\n\n@app.route("/hi")\ndef hi():\n    return "hi"\n' } },
  'php-plain': { files: { 'index.php': '<?php\n\necho "hi";\n' } },
  'php-laravel': { files: { 'composer.json': '{ "name": "example/tiny", "require": { "laravel/framework": "^11" }, "autoload": { "psr-4": { "App\\\\": "app/" } } }\n', artisan: '<?php\n', 'routes/web.php': "<?php\n\nuse App\\Http\\Controllers\\HiController;\nuse Illuminate\\Support\\Facades\\Route;\n\nRoute::get('/hi', [HiController::class, 'index']);\n", 'app/Http/Controllers/HiController.php': "<?php\n\nnamespace App\\Http\\Controllers;\n\nclass HiController\n{\n    public function index()\n    {\n        return 'hi';\n    }\n}\n" }, sees: ['request', '1 URL'] },
  'php-cakephp': { files: { 'composer.json': '{ "name": "example/tiny", "require": { "cakephp/cakephp": "^5" }, "autoload": { "psr-4": { "App\\\\": "src/" } } }\n', 'webroot/index.php': '<?php\n', 'config/routes.php': "<?php\n\nreturn function ($routes) {\n    $routes->scope('/', function ($builder) {\n        $builder->connect('/hi', ['controller' => 'Hi', 'action' => 'index']);\n    });\n};\n", 'src/Controller/HiController.php': '<?php\n\nnamespace App\\Controller;\n\nclass HiController extends AppController\n{\n    public function index()\n    {\n    }\n}\n' }, sees: ['request', '1 URL'] },
  'ruby-rails': { files: { Gemfile: 'gem "rails"\n', 'config/application.rb': 'module Tiny\n  class Application < Rails::Application\n  end\nend\n', 'config/routes.rb': "Rails.application.routes.draw do\n  get '/hi', to: 'hi#index'\nend\n", 'app/controllers/hi_controller.rb': 'class HiController < ApplicationController\n  def index\n  end\nend\n' } },
};

// Another route or another function, in the code of each language.
const MORE = [
  ['.route("/hi", get(hi))', '.route("/hi", get(hi)).route("/new", get(hi))'],
  ['\thttp.HandleFunc("/hi", hi)\n', '\thttp.HandleFunc("/hi", hi)\n\thttp.HandleFunc("/new", hi)\n'],
];

function smallestPages(scratch, out, localPage) {
  const pages = {};
  for (const [name, { files }] of Object.entries(APPS)) {
    const repo = new ScratchRepo(scratch, `smallest-${name}`);
    write(repo.root, files);
    repo.commitAll();
    write(repo.root, { 'README.md': 'Tiny.\n' });
    for (const file of Object.keys(files)) {
      const text = fs.readFileSync(path.join(repo.root, file), 'utf8');
      write(repo.root, { [file]: MORE.reduce((now, [from, to]) => now.replace(from, to), text) });
    }
    repo.commitAll();
    pages[`smallest-${name}`] = out(scratch, `smallest-${name}.html`);
    repo.run(['open', '--out', pages[`smallest-${name}`], '--since', 'HEAD~1']);
    if (name === 'rust-table') pages.smallestLocal = localPage(repo, ['open', '--since', 'HEAD~1'], out(scratch, 'smallest-local.html'));
  }
  return pages;
}

module.exports = { APPS, smallestPages };
