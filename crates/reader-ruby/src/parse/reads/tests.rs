//! Each call and each form of a path of 28a, "How a reader finds a content folder", for Ruby.

use super::Start;
use crate::parse::{RbFile, RbParser};

fn read(source: &str) -> RbFile {
    RbParser::new().expect("parser").code(source)
}

/// The start, the path and `…` for an open path.
fn paths(file: &RbFile) -> Vec<String> {
    file.reads
        .iter()
        .map(|read| {
            let start = match read.start {
                Start::App => "app:",
                Start::File => "file:",
            };
            let end = if read.open { "…" } else { "" };
            format!("{start}{}{end}", read.path)
        })
        .collect()
}

#[test]
fn each_call_of_the_list_counts() {
    for (class, method) in super::READS {
        let source = if method == "[]" {
            format!("{class}[\"content/a.yml\"]\n")
        } else {
            format!("x = 1\n{class}.{method}(\"content/a.yml\")\n")
        };
        assert_eq!(paths(&read(&source)), ["app:content/a.yml"], "{source}");
    }
    for source in [
        "File.write(\"content/a.yml\", x)",
        "File.open(\"content/a.yml\", \"w\")",
        "Dir.mkdir(\"content\")",
        "Other.read(\"content/a.yml\")",
        "read(\"content/a.yml\")",
    ] {
        let file = read(source);
        assert_eq!(
            (paths(&file).len(), file.read_dynamic),
            (0, None),
            "{source}"
        );
    }
}

#[test]
fn each_start_and_each_form_of_a_path() {
    for (expression, path) in [
        ("\"content/faq.yml\"", "app:content/faq.yml"),
        (
            "Rails.root.join(\"content\", \"faq.yml\")",
            "app:/content/faq.yml",
        ),
        ("File.join(Rails.root, \"content\")", "app:/content"),
        ("File.join(__dir__, \"../data\")", "file:/../data"),
        ("File.join(File.dirname(__FILE__), \"data\")", "file:/data"),
        ("\"#{Rails.root}/content/#{slug}.md\"", "app:/content…"),
        (
            "Rails.root.join(\"content\", \"#{slug}.md\")",
            "app:/content…",
        ),
        ("Rails.root.join(\"content\").to_s", "app:/content"),
        ("ROOT.join(\"faq\", name)", "app:/content/faq…"),
        ("dir + \"/a.md\"", "app:/content/a.md"),
        ("Rails.root.join(name)", "app:…"),
    ] {
        let file = read(&format!(
            "class Faq\n  ROOT = Rails.root.join(\"content\").freeze\n\n  def all\n    dir = ROOT\n    File.read({expression})\n  end\nend\n"
        ));
        assert_eq!(paths(&file), [path], "{expression}");
        assert_eq!(file.reads[0].line, 6);
    }
    for expression in [
        "path",
        "\"#{path}/a.md\"",
        "File.join(path, \"a\")",
        "params[:file]",
    ] {
        let file = read(&format!("File.read({expression})"));
        assert_eq!(
            (paths(&file).len(), file.read_dynamic),
            (0, Some(1)),
            "{expression}"
        );
    }
}

#[test]
fn a_glob_stops_at_its_first_sign_and_an_absolute_path_gives_nothing() {
    for (source, path) in [
        ("Dir.glob(\"content/**/*.md\")", "app:content"),
        (
            "Dir[Rails.root.join(\"content\", \"*.{md,yml}\")]",
            "app:/content",
        ),
    ] {
        assert_eq!(paths(&read(source)), [path], "{source}");
    }
    let file = read("File.read(\"/etc/hosts\")");
    assert_eq!((paths(&file).len(), file.read_dynamic), (0, None));
}
