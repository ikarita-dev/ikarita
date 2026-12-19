//! 27d, "Size and speed" (D318, as D387): a Rails app of 1 000 Ruby files
//! of about 5 KB (models, services and controllers in nested modules that
//! name each other) has its map in the time of the tests of D318. Since
//! release B (27e) each model has an association, each controller has its
//! `resources` in `config/routes.rb` and two views. Since release C each
//! service calls a web address, and `config/recurring.yml` has a task for
//! each tenth service. The goal (at most 1
//! second for the release build) is measured on the computer of the
//! measures of 19a.

use super::harness::TestRepo;

/// The path and the text of the file `n`: a class in `module Area<k>` that
/// names the class of the next file. A model also has an association; a
/// controller is `Item<n>Controller` in `item<n>_controller.rb`; a
/// service calls a web address with `Net::HTTP`.
fn ruby_file(n: usize) -> (String, String) {
    let folder = ["models", "services", "controllers"][n % 3];
    let to = (n + 1) % 1_000;
    let area = n % 20;
    let next = format!("Area{}::Item{to}", to % 20);
    let methods: String = (0..60)
        .map(|k| format!("    def step{k}(value)\n      value.to_s + \"a text {k}\"\n    end\n\n"))
        .collect();
    let (class, file, association) = match folder {
        "controllers" => (
            format!("Item{n}Controller"),
            format!("item{n}_controller"),
            String::new(),
        ),
        "models" => (
            format!("Item{n}"),
            format!("item{n}"),
            format!(
                "    belongs_to :item{n}, class_name: \"Area{}::Item{}\"\n",
                (n + 3) % 20,
                (n + 3) % 1_000
            ),
        ),
        _ => (
            format!("Item{n}"),
            format!("item{n}"),
            format!(
                "    BASE = \"https://api.area{area}.dev\"\n    def fetch = Net::HTTP.get(URI(\"#{{BASE}}/items/{n}\"))\n"
            ),
        ),
    };
    let text = format!(
        "# frozen_string_literal: true\n\nmodule Area{area}\n  # The item {n} of the area.\n  class {class}\n{association}    def call = {next}.new\n\n{methods}  end\nend\n"
    );
    (format!("app/{folder}/area{area}/{file}.rb"), text)
}

/// The recurring tasks of release C: one for each tenth service.
fn recurring() -> String {
    let mut text = String::from("production:\n");
    for n in (0..1_000).filter(|n| n % 30 == 1) {
        text.push_str(&format!(
            "  task_{n}:\n    class: Area{}::Item{n}\n    schedule: every day at 3am\n",
            n % 20
        ));
    }
    text
}

/// The routes of the controllers: one `resources` in the namespace of
/// each area.
fn routes() -> String {
    let mut text = String::from("Rails.application.routes.draw do\n");
    for area in 0..20 {
        text.push_str(&format!("  namespace :area{area} do\n"));
        for n in (0..1_000).filter(|n| n % 3 == 2 && n % 20 == area) {
            text.push_str(&format!(
                "    resources :item{n} do\n      get :step1, on: :member\n    end\n"
            ));
        }
        text.push_str("  end\n");
    }
    text.push_str("end\n");
    text
}

#[test]
fn a_thousand_ruby_files_have_their_map_in_time() {
    let repo = TestRepo::new();
    repo.write(
        "Gemfile",
        "source \"https://rubygems.org\"\ngem \"rails\"\n",
    );
    repo.write(
        "config/application.rb",
        "module Large\n  class Application < Rails::Application\n  end\nend\n",
    );
    repo.write("config/routes.rb", &routes());
    repo.write("config/recurring.yml", &recurring());
    for n in 0..1_000 {
        let (path, text) = ruby_file(n);
        repo.write(&path, &text);
        if n % 3 == 2 {
            for view in ["index", "show"] {
                repo.write(
                    &format!("app/views/area{}/item{n}/{view}.html.erb", n % 20),
                    "<h1>Item</h1>\n",
                );
            }
        }
    }
    repo.commit_all();
    let start = std::time::Instant::now();
    let ran = repo.run(&["map", "--json", "--dry-run"]);
    let time = start.elapsed();
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert!(time.as_secs() < 30, "the map took {time:?}");
    let parts = ran.stdout.matches("\"kind\": \"ruby-file\"").count()
        + ran.stdout.matches("\"kind\":\"ruby-file\"").count();
    assert_eq!(parts, 1_000, "each Ruby file is a part");
    // 333 controllers with 8 routes of `resources` and one `get` each.
    let routes = ran.stdout.matches("\"rails-route\"").count();
    assert_eq!(routes, 333 * 9, "each route is an entry point");
    let views = ran.stdout.matches("\"rails-view\"").count();
    assert_eq!(views, 333 * 2, "each view is a page");
    let jobs = ran.stdout.matches("\"recurring-task\"").count();
    assert_eq!(jobs, 34, "each task of config/recurring.yml is a job");
    assert!(
        ran.stdout.contains("web-address:area3.dev"),
        "a service calls its web address"
    );
    // 334 models; the class of the last one names a controller file,
    // whose constant is `Item2Controller`.
    let associations = ran.stdout.matches("\"belongs_to :item").count();
    assert_eq!(associations, 333, "each association is a line");
}
