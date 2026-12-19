use super::{Source, find};
use crate::child::RbFiles;

fn apps(files: &[(&str, &str)]) -> Vec<(String, Source, Option<String>)> {
    let mut repo: Vec<String> = files.iter().map(|(path, _)| (*path).to_owned()).collect();
    repo.sort();
    let mut memory = RbFiles::in_memory(files);
    let found = find(&repo, &mut memory).expect("apps");
    found
        .list
        .into_iter()
        .map(|app| (app.folder, app.source, app.gemspec))
        .collect()
}

#[test]
fn each_step_takes_only_the_folders_that_the_steps_before_did_not_take() {
    let found = apps(&[
        ("Gemfile", ""),
        (
            "config/application.rb",
            "module Shop\n  class Application < Rails::Application\n  end\nend\n",
        ),
        ("config.ru", "run Rails.application\n"),
        ("gems/b/b.gemspec", ""),
        ("gems/b/a.gemspec", ""),
        ("gems/b/Gemfile", ""),
        ("api/config.ru", ""),
        ("tool/Gemfile", ""),
        ("lib/generators/x/templates/t.gemspec", ""),
        ("vendor/bundle/c/c.gemspec", ""),
        ("other/config/application.rb", "class X < Base; end\n"),
    ]);
    assert_eq!(
        found,
        [
            (".".to_owned(), Source::Rails, None),
            ("api".to_owned(), Source::Rack, None),
            (
                "gems/b".to_owned(),
                Source::Gem,
                Some("gems/b/a.gemspec".to_owned())
            ),
            ("tool".to_owned(), Source::Program, None),
        ]
    );
}

#[test]
fn the_owner_is_the_deepest_app_folder() {
    let files = [("Gemfile", ""), ("gems/a/a.gemspec", "")];
    let repo: Vec<String> = files.iter().map(|(p, _)| (*p).to_owned()).collect();
    let mut memory = RbFiles::in_memory(&files);
    let found = find(&repo, &mut memory).expect("apps");
    let folder = |path| found.owner(path).map(|at| found.list[at].folder.as_str());
    assert_eq!(folder("gems/a/lib/a.rb"), Some("gems/a"));
    assert_eq!(folder("gems/ab/lib/a.rb"), Some("."));
    assert_eq!(folder("lib/x.rb"), Some("."));
}

#[test]
fn a_broken_gemfile_is_named() {
    let files = [("Gemfile", "gem \"rails\"\ngem (\n")];
    let repo = vec!["Gemfile".to_owned()];
    let mut memory = RbFiles::in_memory(&files);
    let found = find(&repo, &mut memory).expect("apps");
    assert_eq!(found.unreadable, ["Gemfile"]);
    assert_eq!(found.gemfiles["Gemfile"].gems.len(), 1);
}
