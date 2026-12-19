//! 27d, "Size and speed" (D318, as D387): a Rails app of 1 000 Ruby files
//! of about 5 KB (models, services and controllers in nested modules that
//! name each other) has its map in the time of the tests of D318. The goal
//! (at most 1 second for the release build) is measured on the computer of
//! the measures of 19a.

use super::harness::TestRepo;

/// The path and the text of the file `n`: a class in `module Area<k>` that
/// names the class of the next file.
fn ruby_file(n: usize) -> (String, String) {
    let folder = ["models", "services", "controllers"][n % 3];
    let to = (n + 1) % 1_000;
    let area = n % 20;
    let next = format!("Area{}::Item{to}", to % 20);
    let methods: String = (0..60)
        .map(|k| format!("    def step{k}(value)\n      value.to_s + \"a text {k}\"\n    end\n\n"))
        .collect();
    let text = format!(
        "# frozen_string_literal: true\n\nmodule Area{area}\n  # The item {n} of the area.\n  class Item{n}\n    def call = {next}.new\n\n{methods}  end\nend\n"
    );
    (format!("app/{folder}/area{area}/item{n}.rb"), text)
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
    for n in 0..1_000 {
        let (path, text) = ruby_file(n);
        repo.write(&path, &text);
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
}
