//! The top of a file for the preview of the template view (23b, "The top
//! of a file"; D350): the first 12 lines, each cut at 200 characters, and
//! the line of the first import. The server reads the file of the
//! working folder at the time of the request. The page never holds the
//! text of the code.
//!
//! In a component file the description goes inside its first script
//! block (D382): `above` counts the lines of the list before the place
//! of the comment. When that place is below the first lines, the list
//! starts at the line of the start tag, and `from` is its line.
//!
//! In a Ruby file it goes directly above the class or module that the
//! file is named after, else the first one (27b, "The preview"): when that
//! line is below line 6, the list starts 2 lines above it.

use std::fs;
use std::io::Read as _;
use std::path::Path;

use ikarita_reader_js::top_of;

/// The lines of the top.
pub const LINES: usize = 12;
/// The most characters of one line.
pub const WIDTH: usize = 200;
/// The most bytes that the server reads.
const READ: u64 = 64 * 1024;

/// The highest line of the start tag of a script block for which the list
/// starts at line 1.
const NEAR: u32 = 6;

/// The top of a file.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Top {
    pub lines: Vec<String>,
    /// The line (from 1) of the first `import`, among the lines read.
    pub import: Option<usize>,
    /// The number of first lines of the list before the place of the
    /// description (D382); 0 at the top of the file.
    pub above: usize,
    /// The line (from 1) of the first line of the list.
    pub from: usize,
    /// For a component file with no script block: `html` (an HTML comment
    /// on the first line) or `fence` (the `---` lines of Astro); `ruby`
    /// for a Ruby file.
    pub form: Option<&'static str>,
}

/// The top of the file at the path (from the root). A file that is not a
/// regular file, that is a symbolic link, or that is not text gives an
/// empty list.
#[must_use]
pub fn top_of_file(root: &Path, path: &str) -> Top {
    let full = root.join(path);
    let regular = fs::symlink_metadata(&full).is_ok_and(|meta| meta.is_file());
    let mut bytes = Vec::new();
    let read = regular
        && fs::File::open(&full)
            .and_then(|file| file.take(READ).read_to_end(&mut bytes))
            .is_ok();
    if !read || bytes.contains(&0) {
        return Top::default();
    }
    let text = String::from_utf8_lossy(&bytes);
    let all: Vec<&str> = text.split('\n').collect();
    let import = all
        .iter()
        .position(|line| line.starts_with("import ") || line.starts_with("import{"))
        .map(|at| at + 1);
    let (mut above, mut from, mut form) = (0, 1, None);
    match top_of(path, &text) {
        Some(ikarita_reader_js::Top::Block { line }) if line <= NEAR => {
            above = line as usize;
        }
        Some(ikarita_reader_js::Top::Block { line }) => {
            (above, from) = (1, line as usize);
        }
        Some(ikarita_reader_js::Top::Html) => form = Some("html"),
        Some(ikarita_reader_js::Top::Fence) => form = Some("fence"),
        None => {}
    }
    if path.ends_with(".rb") {
        form = Some("ruby");
        match ikarita_reader_ruby::top_line(path, &text) {
            Some(line) if line <= NEAR => above = line as usize - 1,
            Some(line) => (above, from) = (2, line as usize - 2),
            None => {}
        }
    }
    let lines = all
        .iter()
        .skip(from - 1)
        .take(LINES)
        .map(|line| line.trim_end_matches('\r').chars().take(WIDTH).collect())
        .collect();
    Top {
        lines,
        import,
        above,
        from,
        form,
    }
}

#[cfg(test)]
mod tests {
    use super::top_of_file;

    fn top(path: &str, text: &str) -> super::Top {
        let root = std::env::temp_dir().join(format!(
            "{}-top-{}",
            ikarita_model::NAME,
            std::process::id()
        ));
        let full = root.join(path);
        std::fs::create_dir_all(full.parent().expect("a folder")).expect("folder");
        std::fs::write(&full, text).expect("write");
        top_of_file(&root, path)
    }

    #[test]
    fn the_place_of_the_description_of_a_component_file() {
        let near = top(
            "a/App.vue",
            "<template><a/></template>\n<script setup lang=\"ts\">\nimport A from \"./A.vue\";\n</script>\n",
        );
        assert_eq!((near.above, near.from, near.form), (2, 1, None));
        let far = format!(
            "<template>\n{}</template>\n<script setup>\nimport A from \"./A.vue\";\n</script>\n",
            "<p/>\n".repeat(20)
        );
        let far = top("a/Home.vue", &far);
        assert_eq!((far.above, far.from), (1, 23));
        assert_eq!(far.lines[0], "<script setup>");
        assert_eq!(
            top("a/Badge.vue", "<template><b/></template>\n").form,
            Some("html")
        );
        assert_eq!(top("a/index.astro", "<p/>\n").form, Some("fence"));
        let code = top("a/b.ts", "import a from \"./a\";\n");
        assert_eq!((code.above, code.from, code.form), (0, 1, None));
    }

    #[test]
    fn the_place_of_the_description_of_a_ruby_file() {
        let near = top(
            "app/models/order.rb",
            "# frozen_string_literal: true\n\nclass Order < ApplicationRecord\nend\n",
        );
        assert_eq!((near.above, near.from, near.form), (2, 1, Some("ruby")));
        let far = top(
            "app/services/billing/refund.rb",
            "require \"json\"\nrequire \"net/http\"\nrequire \"uri\"\n\nmodule Billing\n  class Helper\n  end\n\n  class Refund\n  end\nend\n",
        );
        assert_eq!((far.above, far.from), (2, 7));
        assert_eq!(far.lines[2], "  class Refund");
        let script = top("lib/tasks/run.rb", "puts 1\n");
        assert_eq!(
            (script.above, script.from, script.form),
            (0, 1, Some("ruby"))
        );
    }
}
